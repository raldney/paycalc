use std::num::NonZeroU16;
use std::str::FromStr;

use rust_decimal::Decimal;

use crate::config::{ResolvedProfile, DEFAULT_ANNUAL_CDI_PCT, DEFAULT_CASHBACK_PCT};
use crate::domain::{
    self, format_pct, format_pt_br_number, CalculationInput, CalculationResult, RateBasis,
    TaxPolicy,
};

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Field {
    TotalValue = 0,
    PixDiscount = 1,
    Installments = 2,
    Rate = 3,
    Cashback = 4,
}

impl Field {
    pub const ALL: [Field; 5] = [
        Field::TotalValue,
        Field::PixDiscount,
        Field::Installments,
        Field::Rate,
        Field::Cashback,
    ];

    pub const fn index(self) -> usize {
        self as usize
    }

    pub const fn label(self, rate_basis: RateBasis) -> &'static str {
        match self {
            Field::TotalValue => "Valor Total (R$)",
            Field::PixDiscount => "Desconto Pix (%)",
            Field::Installments => "Parcelas (x)",
            Field::Rate => match rate_basis {
                RateBasis::AnnualGross => "CDI Bruto (% a.a.)",
                RateBasis::MonthlyNet => "Rend. Líq. (% a.m.)",
            },
            Field::Cashback => "Cashback (%)",
        }
    }

    pub const fn is_integer(self) -> bool {
        matches!(self, Field::Installments)
    }

    pub const fn next(self) -> Field {
        match self {
            Field::TotalValue => Field::PixDiscount,
            Field::PixDiscount => Field::Installments,
            Field::Installments => Field::Rate,
            Field::Rate => Field::Cashback,
            Field::Cashback => Field::TotalValue,
        }
    }

    pub const fn prev(self) -> Field {
        match self {
            Field::TotalValue => Field::Cashback,
            Field::PixDiscount => Field::TotalValue,
            Field::Installments => Field::PixDiscount,
            Field::Rate => Field::Installments,
            Field::Cashback => Field::Rate,
        }
    }
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Action {
    NextField,
    PrevField,
    InsertChar(char),
    Paste(String),
    Backspace,
    Delete,
    MoveLeft,
    MoveRight,
    MoveHome,
    MoveEnd,
    ScrollUp,
    ScrollDown,
    ToggleIr,
    ToggleRateBasis,
    NextProfile,
    Reset,
    Quit,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum CalcState {
    Incomplete,
    Invalid(String),
    Ready(CalculationResult),
}

#[derive(Debug, Clone)]
pub struct App {
    buffers: [String; 5],
    cursors: [usize; 5],
    profiles: Vec<ResolvedProfile>,
    active_profile_idx: Option<usize>,
    pub rate_basis: RateBasis,
    pub apply_ir: bool,
    pub focused: Field,
    pub scroll_offset: usize,
    pub calc_state: CalcState,
    pub should_quit: bool,
}

impl Default for App {
    fn default() -> Self {
        Self::new()
    }
}

impl App {
    pub fn new() -> Self {
        Self::with_profiles(Vec::new(), None)
    }

    pub fn with_profiles(profiles: Vec<ResolvedProfile>, active_name: Option<&str>) -> Self {
        let active_profile_idx =
            active_name.and_then(|name| profiles.iter().position(|p| p.name == name));

        let (rate_basis, rate_str, apply_ir, cb_str) =
            match active_profile_idx.and_then(|i| profiles.get(i)) {
                Some(p) => (
                    p.rate_basis,
                    format_pt_br_number(p.rate_pct),
                    p.apply_ir,
                    format_pt_br_number(p.cashback_pct),
                ),
                None => (
                    RateBasis::AnnualGross,
                    format_pt_br_number(DEFAULT_ANNUAL_CDI_PCT),
                    true,
                    format_pt_br_number(DEFAULT_CASHBACK_PCT),
                ),
            };

        let buffers = [
            String::new(),
            String::new(),
            String::new(),
            rate_str,
            cb_str,
        ];
        let cursors = [0, 0, 0, buffers[3].chars().count(), buffers[4].chars().count()];
        let mut app = Self {
            buffers,
            cursors,
            profiles,
            active_profile_idx,
            rate_basis,
            apply_ir,
            focused: Field::TotalValue,
            scroll_offset: 0,
            calc_state: CalcState::Incomplete,
            should_quit: false,
        };
        app.recalculate();
        app
    }

    pub fn profiles(&self) -> &[ResolvedProfile] {
        &self.profiles
    }

    pub fn active_profile_name(&self) -> Option<&str> {
        self.active_profile_idx
            .and_then(|i| self.profiles.get(i))
            .map(|p| p.name.as_str())
    }

    pub fn buffer(&self, field: Field) -> &str {
        &self.buffers[field.index()]
    }

    pub fn cursor(&self, field: Field) -> usize {
        self.cursors[field.index()]
    }

    pub fn implied_companion_rate(&self) -> Option<String> {
        let raw = self.buffer(Field::Rate).trim();
        if raw.is_empty() {
            return None;
        }
        let val = parse_pt_br_decimal(raw).ok()?;
        match self.rate_basis {
            RateBasis::AnnualGross => {
                let monthly = domain::monthly_from_annual_pct(val).ok()?;
                Some(format!("≈ {} a.m. bruto", format_pct(monthly)))
            }
            RateBasis::MonthlyNet => {
                let annual = domain::annualized_rate_pct(val).ok()?;
                Some(format!("≈ {} a.a. líq.", format_pct(annual)))
            }
        }
    }

    pub fn handle(&mut self, action: Action) {
        match action {
            Action::NextField => {
                self.focused = self.focused.next();
            }
            Action::PrevField => {
                self.focused = self.focused.prev();
            }
            Action::InsertChar(ch) => {
                self.insert_char(ch);
                self.scroll_offset = 0;
                self.recalculate();
            }
            Action::Paste(text) => {
                self.paste_text(&text);
                self.scroll_offset = 0;
                self.recalculate();
            }
            Action::Backspace => {
                self.backspace();
                self.scroll_offset = 0;
                self.recalculate();
            }
            Action::Delete => {
                self.delete();
                self.scroll_offset = 0;
                self.recalculate();
            }
            Action::MoveLeft => {
                let idx = self.focused.index();
                self.cursors[idx] = self.cursors[idx].saturating_sub(1);
            }
            Action::MoveRight => {
                let idx = self.focused.index();
                let len = self.buffers[idx].chars().count();
                if self.cursors[idx] < len {
                    self.cursors[idx] += 1;
                }
            }
            Action::MoveHome => {
                self.cursors[self.focused.index()] = 0;
            }
            Action::MoveEnd => {
                let idx = self.focused.index();
                self.cursors[idx] = self.buffers[idx].chars().count();
            }
            Action::ScrollUp => {
                self.scroll_offset = self.scroll_offset.saturating_sub(4);
            }
            Action::ScrollDown => {
                if let CalcState::Ready(ref res) = self.calc_state {
                    let max_offset = res.monthly_ledger.len().saturating_sub(1);
                    self.scroll_offset = (self.scroll_offset + 4).min(max_offset);
                }
            }
            Action::ToggleIr => {
                if self.rate_basis == RateBasis::AnnualGross {
                    self.apply_ir = !self.apply_ir;
                    self.recalculate();
                }
            }
            Action::ToggleRateBasis => {
                self.toggle_rate_basis();
                self.scroll_offset = 0;
                self.recalculate();
            }
            Action::NextProfile => {
                self.cycle_profile();
                self.scroll_offset = 0;
                self.recalculate();
            }
            Action::Reset => {
                let profiles = self.profiles.clone();
                let active_name = self.active_profile_name().map(str::to_string);
                *self = Self::with_profiles(profiles, active_name.as_deref());
            }
            Action::Quit => {
                self.should_quit = true;
            }
        }
    }

    fn toggle_rate_basis(&mut self) {
        let current_val = parse_pt_br_decimal(self.buffer(Field::Rate)).ok();
        match self.rate_basis {
            RateBasis::AnnualGross => {
                self.rate_basis = RateBasis::MonthlyNet;
                self.apply_ir = false;
                if let Some(annual) = current_val {
                    if let Ok(monthly) = domain::monthly_from_annual_pct(annual) {
                        let s = format_pt_br_number(monthly);
                        self.cursors[Field::Rate.index()] = s.chars().count();
                        self.buffers[Field::Rate.index()] = s;
                    }
                }
            }
            RateBasis::MonthlyNet => {
                self.rate_basis = RateBasis::AnnualGross;
                self.apply_ir = true;
                if let Some(monthly) = current_val {
                    if let Ok(annual) = domain::annualized_rate_pct(monthly) {
                        let s = format_pt_br_number(annual);
                        self.cursors[Field::Rate.index()] = s.chars().count();
                        self.buffers[Field::Rate.index()] = s;
                    }
                }
            }
        }
    }

    fn cycle_profile(&mut self) {
        if self.profiles.is_empty() {
            return;
        }
        let next_idx = match self.active_profile_idx {
            Some(i) => (i + 1) % self.profiles.len(),
            None => 0,
        };
        self.active_profile_idx = Some(next_idx);
        let profile = &self.profiles[next_idx];
        self.rate_basis = profile.rate_basis;
        self.apply_ir = profile.apply_ir;
        let rate_str = format_pt_br_number(profile.rate_pct);
        let cb_str = format_pt_br_number(profile.cashback_pct);
        self.cursors[Field::Rate.index()] = rate_str.chars().count();
        self.cursors[Field::Cashback.index()] = cb_str.chars().count();
        self.buffers[Field::Rate.index()] = rate_str;
        self.buffers[Field::Cashback.index()] = cb_str;
    }

    fn insert_char(&mut self, ch: char) {
        let field = self.focused;
        let idx = field.index();
        let max_len = if field.is_integer() { 4 } else { 16 };
        if self.buffers[idx].chars().count() >= max_len {
            return;
        }

        let accepted = if field.is_integer() {
            ch.is_ascii_digit()
        } else if ch == ',' || ch == '.' {
            !self.buffers[idx].contains(',') && !self.buffers[idx].contains('.')
        } else {
            ch.is_ascii_digit()
        };

        if !accepted {
            return;
        }

        let byte_pos = char_to_byte_idx(&self.buffers[idx], self.cursors[idx]);
        self.buffers[idx].insert(byte_pos, ch);
        self.cursors[idx] += 1;
    }

    fn paste_text(&mut self, raw: &str) {
        let field = self.focused;
        let sanitized = sanitize_paste(raw, field.is_integer());
        if sanitized.is_empty() {
            return;
        }
        let idx = field.index();
        let max_len = if field.is_integer() { 4 } else { 16 };
        let truncated: String = sanitized.chars().take(max_len).collect();
        self.cursors[idx] = truncated.chars().count();
        self.buffers[idx] = truncated;
    }

    fn backspace(&mut self) {
        let idx = self.focused.index();
        if self.cursors[idx] == 0 {
            return;
        }
        let target_char = self.cursors[idx] - 1;
        let start = char_to_byte_idx(&self.buffers[idx], target_char);
        let end = char_to_byte_idx(&self.buffers[idx], self.cursors[idx]);
        self.buffers[idx].replace_range(start..end, "");
        self.cursors[idx] -= 1;
    }

    fn delete(&mut self) {
        let idx = self.focused.index();
        let len = self.buffers[idx].chars().count();
        if self.cursors[idx] >= len {
            return;
        }
        let start = char_to_byte_idx(&self.buffers[idx], self.cursors[idx]);
        let end = char_to_byte_idx(&self.buffers[idx], self.cursors[idx] + 1);
        self.buffers[idx].replace_range(start..end, "");
    }

    pub fn recalculate(&mut self) {
        if self.buffers.iter().any(|b| b.trim().is_empty()) {
            self.calc_state = CalcState::Incomplete;
            return;
        }

        let total_value = match parse_pt_br_decimal(self.buffer(Field::TotalValue)) {
            Ok(v) => v,
            Err(msg) => {
                self.calc_state = CalcState::Invalid(format!("Valor Total inválido: {msg}"));
                return;
            }
        };

        let pix_discount_pct = match parse_pt_br_decimal(self.buffer(Field::PixDiscount)) {
            Ok(v) => v,
            Err(msg) => {
                self.calc_state = CalcState::Invalid(format!("Desconto Pix inválido: {msg}"));
                return;
            }
        };

        let installments_raw: u16 = match self.buffer(Field::Installments).trim().parse() {
            Ok(v) => v,
            Err(_) => {
                self.calc_state =
                    CalcState::Invalid("Parcelas deve ser um inteiro entre 1 e 120".to_string());
                return;
            }
        };
        let Some(installments) = NonZeroU16::new(installments_raw) else {
            self.calc_state =
                CalcState::Invalid("Parcelas devem estar entre 1 e 120".to_string());
            return;
        };

        let rate_val = match parse_pt_br_decimal(self.buffer(Field::Rate)) {
            Ok(v) => v,
            Err(msg) => {
                self.calc_state = CalcState::Invalid(format!("Taxa de rendimento inválida: {msg}"));
                return;
            }
        };

        let cashback_pct = match parse_pt_br_decimal(self.buffer(Field::Cashback)) {
            Ok(v) => v,
            Err(msg) => {
                self.calc_state = CalcState::Invalid(format!("Cashback inválido: {msg}"));
                return;
            }
        };

        let input_res = match self.rate_basis {
            RateBasis::AnnualGross => {
                let policy = if self.apply_ir {
                    TaxPolicy::RegressiveIr
                } else {
                    TaxPolicy::None
                };
                CalculationInput::from_annual_cdi(
                    total_value,
                    pix_discount_pct,
                    installments,
                    rate_val,
                    cashback_pct,
                    policy,
                )
            }
            RateBasis::MonthlyNet => Ok(CalculationInput {
                total_value,
                pix_discount_pct,
                installments,
                monthly_net_rate_pct: rate_val,
                cashback_pct,
                tax_policy: TaxPolicy::None,
            }),
        };

        match input_res.and_then(|input| domain::calculate(&input)) {
            Ok(res) => self.calc_state = CalcState::Ready(res),
            Err(err) => self.calc_state = CalcState::Invalid(err.to_string()),
        }
    }
}

pub fn sanitize_paste(raw: &str, integer_only: bool) -> String {
    let cleaned = raw
        .trim()
        .replace("R$", "")
        .replace("r$", "")
        .replace(['%', ' '], "");

    if integer_only {
        return cleaned.chars().filter(|c| c.is_ascii_digit()).collect();
    }

    let has_dot = cleaned.contains('.');
    let has_comma = cleaned.contains(',');

    let normalized = if has_dot && has_comma {
        let last_dot = cleaned.rfind('.').unwrap_or(0);
        let last_comma = cleaned.rfind(',').unwrap_or(0);
        if last_comma > last_dot {
            cleaned.replace('.', "")
        } else {
            cleaned.replace(',', "")
        }
    } else {
        cleaned
    };

    let mut out = String::with_capacity(normalized.len());
    let mut seen_sep = false;
    for ch in normalized.chars() {
        if ch.is_ascii_digit() {
            out.push(ch);
        } else if (ch == ',' || ch == '.') && !seen_sep {
            out.push(',');
            seen_sep = true;
        }
    }
    out
}

pub fn parse_pt_br_decimal(raw: &str) -> Result<Decimal, &'static str> {
    let cleaned = raw
        .trim()
        .replace("R$", "")
        .replace("r$", "")
        .replace(['%', ' '], "");

    if cleaned.is_empty() {
        return Err("campo vazio");
    }

    let has_dot = cleaned.contains('.');
    let has_comma = cleaned.contains(',');

    let normalized = if has_dot && has_comma {
        let last_dot = cleaned.rfind('.').unwrap_or(0);
        let last_comma = cleaned.rfind(',').unwrap_or(0);
        if last_comma > last_dot {
            cleaned.replace('.', "").replace(',', ".")
        } else {
            cleaned.replace(',', "")
        }
    } else if has_comma {
        if cleaned.matches(',').count() > 1 {
            return Err("múltiplas vírgulas");
        }
        cleaned.replace(',', ".")
    } else {
        if cleaned.matches('.').count() > 1 {
            return Err("múltiplos pontos");
        }
        cleaned
    };

    Decimal::from_str(&normalized).map_err(|_| "formato numérico inválido")
}

fn char_to_byte_idx(s: &str, char_idx: usize) -> usize {
    s.char_indices()
        .nth(char_idx)
        .map_or(s.len(), |(byte_idx, _)| byte_idx)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::domain::Verdict;
    use rust_decimal::dec;

    #[test]
    fn parses_pt_br_and_us_decimals() {
        assert_eq!(parse_pt_br_decimal("1000,50").unwrap(), dec!(1000.50));
        assert_eq!(parse_pt_br_decimal("1000.50").unwrap(), dec!(1000.50));
        assert_eq!(parse_pt_br_decimal("R$ 1.299,90").unwrap(), dec!(1299.90));
        assert_eq!(parse_pt_br_decimal("1,299.90").unwrap(), dec!(1299.90));
        assert!(parse_pt_br_decimal("1,2,3").is_err());
    }

    #[test]
    fn paste_sanitizes_brl_currency() {
        let mut app = App::new();
        app.handle(Action::Paste("R$ 1.299,90".to_string()));
        assert_eq!(app.buffer(Field::TotalValue), "1299,90");
        assert_eq!(app.cursor(Field::TotalValue), 7);
    }

    #[test]
    fn reactive_calculation_with_v2_ir_toggle() {
        let mut app = App::new();
        assert_eq!(app.rate_basis, RateBasis::AnnualGross);
        assert!(app.apply_ir);

        app.handle(Action::Paste("1000".into()));
        app.handle(Action::NextField);
        app.handle(Action::Paste("5".into()));
        app.handle(Action::NextField);
        app.handle(Action::Paste("10".into()));
        app.handle(Action::NextField);
        app.handle(Action::NextField);
        app.handle(Action::Paste("0".into()));

        // With 14.25% a.a. + Regressive IR + 0% cashback + 5% Pix -> Pix wins
        let res_ir = match &app.calc_state {
            CalcState::Ready(r) => r.clone(),
            other => panic!("expected Ready, got {other:?}"),
        };
        assert_eq!(res_ir.verdict, Verdict::Pix);
        assert!(res_ir.total_tax_paid > Decimal::ZERO);

        // Toggle IR off (e.g. LCI/LCA) -> Card wins!
        app.handle(Action::ToggleIr);
        assert!(!app.apply_ir);
        let res_no_ir = match &app.calc_state {
            CalcState::Ready(r) => r.clone(),
            other => panic!("expected Ready, got {other:?}"),
        };
        assert_eq!(res_no_ir.verdict, Verdict::Card);
        assert_eq!(res_no_ir.total_tax_paid, Decimal::ZERO);
    }

    #[test]
    fn toggle_rate_basis_converts_between_annual_and_monthly() {
        let mut app = App::new();
        assert_eq!(app.buffer(Field::Rate), "14,25");
        app.handle(Action::ToggleRateBasis);
        assert_eq!(app.rate_basis, RateBasis::MonthlyNet);
        assert!(!app.apply_ir);
        assert_eq!(app.buffer(Field::Rate), "1,12");
    }

    #[test]
    fn invalid_zero_installments_returns_validation_error_without_panic() {
        let mut app = App::new();
        app.handle(Action::Paste("1000".to_string()));
        app.handle(Action::NextField);
        app.handle(Action::Paste("5".to_string()));
        app.handle(Action::NextField);
        app.handle(Action::InsertChar('0'));

        assert!(matches!(app.calc_state, CalcState::Invalid(_)));
    }

    #[test]
    fn reset_restores_defaults_and_clears_inputs() {
        let mut app = App::new();
        app.handle(Action::Paste("500".to_string()));
        app.handle(Action::NextField);
        app.handle(Action::Reset);
        assert_eq!(app.focused, Field::TotalValue);
        assert_eq!(app.buffer(Field::TotalValue), "");
        assert_eq!(app.buffer(Field::Rate), "14,25");
        assert_eq!(app.buffer(Field::Cashback), "1,00");
        assert_eq!(app.calc_state, CalcState::Incomplete);
    }

    #[test]
    fn cycles_loaded_profiles_and_recalculates() {
        let profiles = vec![
            ResolvedProfile {
                name: "xp".to_string(),
                rate_basis: RateBasis::AnnualGross,
                rate_pct: dec!(14.25),
                apply_ir: true,
                cashback_pct: dec!(1.00),
            },
            ResolvedProfile {
                name: "lci".to_string(),
                rate_basis: RateBasis::AnnualGross,
                rate_pct: dec!(12.00),
                apply_ir: false,
                cashback_pct: dec!(2.00),
            },
        ];
        let mut app = App::with_profiles(profiles, Some("xp"));
        assert_eq!(app.active_profile_name(), Some("xp"));
        assert!(app.apply_ir);

        app.handle(Action::NextProfile);
        assert_eq!(app.active_profile_name(), Some("lci"));
        assert!(!app.apply_ir);
        assert_eq!(app.buffer(Field::Rate), "12,00");
        assert_eq!(app.buffer(Field::Cashback), "2,00");

        app.handle(Action::NextProfile);
        assert_eq!(app.active_profile_name(), Some("xp"));
        assert!(app.apply_ir);
    }
}
