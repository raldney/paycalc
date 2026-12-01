use std::num::NonZeroU16;

use rust_decimal::{dec, Decimal, RoundingStrategy};
use thiserror::Error;

pub const MAX_TOTAL_VALUE: Decimal = dec!(10_000_000);
pub const MAX_INSTALLMENTS: u16 = 120;
pub const MAX_RATE_PCT: Decimal = dec!(50);
pub const MAX_ANNUAL_RATE_PCT: Decimal = dec!(200);
pub const MAX_CASHBACK_PCT: Decimal = dec!(50);

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum TaxPolicy {
    None,
    RegressiveIr,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum RateBasis {
    MonthlyNet,
    AnnualGross,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct CalculationInput {
    pub total_value: Decimal,
    pub pix_discount_pct: Decimal,
    pub installments: NonZeroU16,
    pub monthly_net_rate_pct: Decimal,
    pub cashback_pct: Decimal,
    pub tax_policy: TaxPolicy,
}

impl CalculationInput {
    pub fn from_annual_cdi(
        total_value: Decimal,
        pix_discount_pct: Decimal,
        installments: NonZeroU16,
        annual_cdi_pct: Decimal,
        cashback_pct: Decimal,
        tax_policy: TaxPolicy,
    ) -> Result<Self, CalcError> {
        let monthly_gross_pct = monthly_from_annual_pct(annual_cdi_pct)?;
        Ok(Self {
            total_value,
            pix_discount_pct,
            installments,
            monthly_net_rate_pct: monthly_gross_pct,
            cashback_pct,
            tax_policy,
        })
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Verdict {
    Card,
    Pix,
    Tie,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct MonthSnapshot {
    pub month: u16,
    pub starting_balance: Decimal,
    pub yield_earned: Decimal,
    pub tax_paid: Decimal,
    pub installment_paid: Decimal,
    pub cashback_earned: Decimal,
    pub ending_balance: Decimal,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct CalculationResult {
    pub pix_outflow: Decimal,
    pub installment_value: Decimal,
    pub total_cashback: Decimal,
    pub total_tax_paid: Decimal,
    pub card_present_value: Decimal,
    pub present_value_advantage: Decimal,
    pub future_value_balance: Decimal,
    pub break_even_pix_discount_pct: Decimal,
    pub verdict: Verdict,
    pub monthly_ledger: Vec<MonthSnapshot>,
}

#[derive(Debug, Error, Clone, PartialEq, Eq)]
pub enum CalcError {
    #[error("Valor Total deve estar entre R$ 0,01 e R$ 10.000.000,00")]
    InvalidTotalValue,
    #[error("Desconto Pix deve estar entre 0% e 99,99%")]
    InvalidPixDiscount,
    #[error("Parcelas devem estar entre 1 e 120")]
    InvalidInstallments,
    #[error("Rendimento mensal deve estar entre 0% e 50%")]
    InvalidMonthlyRate,
    #[error("CDI anual deve estar entre 0% e 200%")]
    InvalidAnnualRate,
    #[error("Cashback deve estar entre 0% e 50%")]
    InvalidCashback,
    #[error("Overflow numérico durante o cálculo")]
    ArithmeticOverflow,
}

pub fn round_currency(value: Decimal) -> Decimal {
    value.round_dp_with_strategy(2, RoundingStrategy::MidpointAwayFromZero)
}

/// Brazilian Receita Federal Regressive Income Tax (IR) rate by elapsed month (30 days/month):
/// - <= 180 days (months 1..=6): 22.5%
/// - 181..=360 days (months 7..=12): 20.0%
/// - 361..=720 days (months 13..=24): 17.5%
/// - > 720 days (months > 24): 15.0%
pub const fn regressive_ir_rate(month: u16) -> Decimal {
    if month <= 6 {
        dec!(0.225)
    } else if month <= 12 {
        dec!(0.200)
    } else if month <= 24 {
        dec!(0.175)
    } else {
        dec!(0.150)
    }
}

pub fn annualized_rate_pct(monthly_rate_pct: Decimal) -> Result<Decimal, CalcError> {
    if monthly_rate_pct < Decimal::ZERO || monthly_rate_pct > MAX_RATE_PCT {
        return Err(CalcError::InvalidMonthlyRate);
    }
    let r = monthly_rate_pct
        .checked_div(dec!(100))
        .ok_or(CalcError::ArithmeticOverflow)?;
    let one_plus_r = Decimal::ONE
        .checked_add(r)
        .ok_or(CalcError::ArithmeticOverflow)?;
    let mut factor = Decimal::ONE;
    for _ in 0..12 {
        factor = factor
            .checked_mul(one_plus_r)
            .ok_or(CalcError::ArithmeticOverflow)?;
    }
    factor
        .checked_sub(Decimal::ONE)
        .and_then(|v| v.checked_mul(dec!(100)))
        .ok_or(CalcError::ArithmeticOverflow)
}

/// Pure-Decimal compound conversion: r_m = ((1 + r_aa)^(1/12) - 1) * 100
/// Computed via Newton-Raphson on x^12 = (1 + r_aa) with zero floating-point drift.
pub fn monthly_from_annual_pct(annual_rate_pct: Decimal) -> Result<Decimal, CalcError> {
    if annual_rate_pct < Decimal::ZERO || annual_rate_pct > MAX_ANNUAL_RATE_PCT {
        return Err(CalcError::InvalidAnnualRate);
    }
    if annual_rate_pct.is_zero() {
        return Ok(Decimal::ZERO);
    }

    let r_aa = annual_rate_pct
        .checked_div(dec!(100))
        .ok_or(CalcError::ArithmeticOverflow)?;
    let target = Decimal::ONE
        .checked_add(r_aa)
        .ok_or(CalcError::ArithmeticOverflow)?;

    let mut x = Decimal::ONE
        .checked_add(
            r_aa.checked_div(dec!(12))
                .ok_or(CalcError::ArithmeticOverflow)?,
        )
        .ok_or(CalcError::ArithmeticOverflow)?;

    for _ in 0..16 {
        let mut x11 = Decimal::ONE;
        for _ in 0..11 {
            x11 = x11.checked_mul(x).ok_or(CalcError::ArithmeticOverflow)?;
        }
        let term = target.checked_div(x11).ok_or(CalcError::ArithmeticOverflow)?;
        let next = dec!(11)
            .checked_mul(x)
            .and_then(|v| v.checked_add(term))
            .and_then(|v| v.checked_div(dec!(12)))
            .ok_or(CalcError::ArithmeticOverflow)?;
        if (next - x).abs() <= dec!(0.000000000000000000000001) {
            x = next;
            break;
        }
        x = next;
    }

    x.checked_sub(Decimal::ONE)
        .and_then(|v| v.checked_mul(dec!(100)))
        .ok_or(CalcError::ArithmeticOverflow)
}

pub fn calculate(input: &CalculationInput) -> Result<CalculationResult, CalcError> {
    if input.total_value <= Decimal::ZERO || input.total_value > MAX_TOTAL_VALUE {
        return Err(CalcError::InvalidTotalValue);
    }
    if input.pix_discount_pct < Decimal::ZERO || input.pix_discount_pct >= dec!(100) {
        return Err(CalcError::InvalidPixDiscount);
    }
    let n = input.installments.get();
    if n == 0 || n > MAX_INSTALLMENTS {
        return Err(CalcError::InvalidInstallments);
    }
    if input.monthly_net_rate_pct < Decimal::ZERO || input.monthly_net_rate_pct > MAX_RATE_PCT {
        return Err(CalcError::InvalidMonthlyRate);
    }
    if input.cashback_pct < Decimal::ZERO || input.cashback_pct > MAX_CASHBACK_PCT {
        return Err(CalcError::InvalidCashback);
    }

    let d = input
        .pix_discount_pct
        .checked_div(dec!(100))
        .ok_or(CalcError::ArithmeticOverflow)?;
    let r = input
        .monthly_net_rate_pct
        .checked_div(dec!(100))
        .ok_or(CalcError::ArithmeticOverflow)?;
    let cb = input
        .cashback_pct
        .checked_div(dec!(100))
        .ok_or(CalcError::ArithmeticOverflow)?;

    let one_minus_d = Decimal::ONE
        .checked_sub(d)
        .ok_or(CalcError::ArithmeticOverflow)?;
    let pix_outflow = input
        .total_value
        .checked_mul(one_minus_d)
        .ok_or(CalcError::ArithmeticOverflow)?;

    let n_dec = Decimal::from(n);
    let installment_value = input
        .total_value
        .checked_div(n_dec)
        .ok_or(CalcError::ArithmeticOverflow)?;
    let total_cashback = input
        .total_value
        .checked_mul(cb)
        .ok_or(CalcError::ArithmeticOverflow)?;
    let monthly_cashback = installment_value
        .checked_mul(cb)
        .ok_or(CalcError::ArithmeticOverflow)?;
    let net_installment = installment_value
        .checked_sub(monthly_cashback)
        .ok_or(CalcError::ArithmeticOverflow)?;

    let mut balance = pix_outflow;
    let mut discount_factor = Decimal::ONE;
    let mut card_present_value = Decimal::ZERO;
    let mut total_tax_paid = Decimal::ZERO;
    let mut monthly_ledger = Vec::with_capacity(usize::from(n));

    for month in 1..=n {
        let starting_balance = balance;
        let gross_yield = starting_balance
            .checked_mul(r)
            .ok_or(CalcError::ArithmeticOverflow)?;

        let ir_rate = match input.tax_policy {
            TaxPolicy::None => Decimal::ZERO,
            TaxPolicy::RegressiveIr => regressive_ir_rate(month),
        };

        let tax_paid = if gross_yield > Decimal::ZERO && !ir_rate.is_zero() {
            gross_yield
                .checked_mul(ir_rate)
                .ok_or(CalcError::ArithmeticOverflow)?
        } else {
            Decimal::ZERO
        };

        let net_yield = gross_yield
            .checked_sub(tax_paid)
            .ok_or(CalcError::ArithmeticOverflow)?;

        let ending_balance = starting_balance
            .checked_add(net_yield)
            .and_then(|v| v.checked_sub(installment_value))
            .and_then(|v| v.checked_add(monthly_cashback))
            .ok_or(CalcError::ArithmeticOverflow)?;

        total_tax_paid = total_tax_paid
            .checked_add(tax_paid)
            .ok_or(CalcError::ArithmeticOverflow)?;

        monthly_ledger.push(MonthSnapshot {
            month,
            starting_balance,
            yield_earned: net_yield,
            tax_paid,
            installment_paid: installment_value,
            cashback_earned: monthly_cashback,
            ending_balance,
        });
        balance = ending_balance;

        let effective_r = r
            .checked_mul(
                Decimal::ONE
                    .checked_sub(ir_rate)
                    .ok_or(CalcError::ArithmeticOverflow)?,
            )
            .ok_or(CalcError::ArithmeticOverflow)?;
        let one_plus_eff = Decimal::ONE
            .checked_add(effective_r)
            .ok_or(CalcError::ArithmeticOverflow)?;
        discount_factor = discount_factor
            .checked_mul(one_plus_eff)
            .ok_or(CalcError::ArithmeticOverflow)?;
        let discounted_payment = net_installment
            .checked_div(discount_factor)
            .ok_or(CalcError::ArithmeticOverflow)?;
        card_present_value = card_present_value
            .checked_add(discounted_payment)
            .ok_or(CalcError::ArithmeticOverflow)?;
    }

    let present_value_advantage = pix_outflow
        .checked_sub(card_present_value)
        .ok_or(CalcError::ArithmeticOverflow)?;

    let break_even_ratio = card_present_value
        .checked_div(input.total_value)
        .ok_or(CalcError::ArithmeticOverflow)?;
    let break_even_pix_discount_pct = Decimal::ONE
        .checked_sub(break_even_ratio)
        .and_then(|v| v.checked_mul(dec!(100)))
        .ok_or(CalcError::ArithmeticOverflow)?;

    let rounded_vp = round_currency(present_value_advantage);
    let verdict = if rounded_vp > Decimal::ZERO {
        Verdict::Card
    } else if rounded_vp < Decimal::ZERO {
        Verdict::Pix
    } else {
        Verdict::Tie
    };

    Ok(CalculationResult {
        pix_outflow,
        installment_value,
        total_cashback,
        total_tax_paid,
        card_present_value,
        present_value_advantage,
        future_value_balance: balance,
        break_even_pix_discount_pct,
        verdict,
        monthly_ledger,
    })
}

pub fn format_pt_br_number(value: Decimal) -> String {
    let rounded = round_currency(value);
    let is_negative = rounded.is_sign_negative() && !rounded.is_zero();
    let abs = rounded.abs();
    let raw = format!("{abs:.2}");
    let (int_part, frac_part) = raw.split_once('.').unwrap_or((&raw, "00"));

    let mut grouped = String::with_capacity(int_part.len() + int_part.len() / 3);
    for (idx, ch) in int_part.chars().rev().enumerate() {
        if idx > 0 && idx % 3 == 0 {
            grouped.push('.');
        }
        grouped.push(ch);
    }
    let int_formatted: String = grouped.chars().rev().collect();

    if is_negative {
        format!("-{int_formatted},{frac_part}")
    } else {
        format!("{int_formatted},{frac_part}")
    }
}

pub fn format_brl(value: Decimal) -> String {
    let rounded = round_currency(value);
    if rounded.is_sign_negative() && !rounded.is_zero() {
        format!("-R$ {}", format_pt_br_number(rounded.abs()))
    } else {
        format!("R$ {}", format_pt_br_number(rounded.abs()))
    }
}

pub fn format_signed_brl(value: Decimal) -> String {
    let rounded = round_currency(value);
    if rounded > Decimal::ZERO {
        format!("+ R$ {}", format_pt_br_number(rounded))
    } else if rounded < Decimal::ZERO {
        format!("- R$ {}", format_pt_br_number(rounded.abs()))
    } else {
        "R$ 0,00".to_string()
    }
}

pub fn format_pct(value: Decimal) -> String {
    format!("{}%", format_pt_br_number(value))
}

#[cfg(test)]
mod tests {
    use super::*;
    use proptest::prelude::*;

    fn make_input(
        total_value: Decimal,
        pix_discount_pct: Decimal,
        installments: u16,
        monthly_net_rate_pct: Decimal,
        cashback_pct: Decimal,
    ) -> CalculationInput {
        CalculationInput {
            total_value,
            pix_discount_pct,
            installments: NonZeroU16::new(installments).unwrap(),
            monthly_net_rate_pct,
            cashback_pct,
            tax_policy: TaxPolicy::None,
        }
    }

    #[test]
    fn golden_card_wins() {
        let input = make_input(dec!(1000), dec!(2), 10, dec!(0.85), dec!(1));
        let res = calculate(&input).unwrap();
        assert_eq!(res.verdict, Verdict::Card);
        assert_eq!(round_currency(res.pix_outflow), dec!(980.00));
        assert_eq!(round_currency(res.total_cashback), dec!(10.00));
        assert_eq!(round_currency(res.total_tax_paid), dec!(0.00));
        assert_eq!(round_currency(res.present_value_advantage), dec!(34.75));
        assert_eq!(round_currency(res.future_value_balance), dec!(37.82));
        assert_eq!(round_currency(res.break_even_pix_discount_pct), dec!(5.48));
        assert_eq!(res.monthly_ledger.len(), 10);
        assert_eq!(round_currency(res.monthly_ledger[0].ending_balance), dec!(889.33));
        assert_eq!(round_currency(res.monthly_ledger[9].ending_balance), dec!(37.82));
    }

    #[test]
    fn golden_pix_wins() {
        let input = make_input(dec!(1000), dec!(10), 3, dec!(0.85), dec!(1));
        let res = calculate(&input).unwrap();
        assert_eq!(res.verdict, Verdict::Pix);
        assert_eq!(round_currency(res.pix_outflow), dec!(900.00));
        assert_eq!(round_currency(res.present_value_advantage), dec!(-73.41));
        assert_eq!(round_currency(res.future_value_balance), dec!(-75.29));
        assert_eq!(round_currency(res.break_even_pix_discount_pct), dec!(2.66));
    }

    #[test]
    fn golden_repeating_installment_100_div_3() {
        let input = make_input(dec!(100), dec!(0), 3, dec!(0.85), dec!(0));
        let res = calculate(&input).unwrap();
        assert_eq!(res.verdict, Verdict::Card);
        assert_eq!(round_currency(res.pix_outflow), dec!(100.00));
        assert_eq!(round_currency(res.present_value_advantage), dec!(1.68));
        assert_eq!(round_currency(res.future_value_balance), dec!(1.72));
        assert_eq!(round_currency(res.break_even_pix_discount_pct), dec!(1.68));
    }

    #[test]
    fn golden_exact_tie() {
        let input = make_input(dec!(1000), dec!(0), 1, dec!(0), dec!(0));
        let res = calculate(&input).unwrap();
        assert_eq!(res.verdict, Verdict::Tie);
        assert_eq!(round_currency(res.present_value_advantage), dec!(0.00));
        assert_eq!(round_currency(res.future_value_balance), dec!(0.00));
        assert_eq!(round_currency(res.break_even_pix_discount_pct), dec!(0.00));
    }

    #[test]
    fn annualized_and_monthly_conversion_roundtrip() {
        let aa = annualized_rate_pct(dec!(0.85)).unwrap();
        assert_eq!(round_currency(aa), dec!(10.69));

        let monthly = monthly_from_annual_pct(dec!(14.25)).unwrap();
        assert_eq!(round_currency(monthly), dec!(1.12));
        let back = annualized_rate_pct(monthly).unwrap();
        assert_eq!(round_currency(back), dec!(14.25));
    }

    #[test]
    fn regressive_ir_reduces_card_advantage_and_flips_borderline_verdict() {
        // R$ 1.000, 5% Pix, 10x, 14.25% a.a. gross, 0% cashback:
        // Without IR -> Card wins; With Regressive IR (22.5% M1..M6, 20% M7..M10) -> Pix wins!
        let gross = CalculationInput::from_annual_cdi(
            dec!(1000),
            dec!(5),
            NonZeroU16::new(10).unwrap(),
            dec!(14.25),
            dec!(0),
            TaxPolicy::None,
        )
        .unwrap();
        let net = CalculationInput::from_annual_cdi(
            dec!(1000),
            dec!(5),
            NonZeroU16::new(10).unwrap(),
            dec!(14.25),
            dec!(0),
            TaxPolicy::RegressiveIr,
        )
        .unwrap();

        let res_gross = calculate(&gross).unwrap();
        let res_net = calculate(&net).unwrap();

        assert_eq!(res_gross.verdict, Verdict::Card);
        assert_eq!(res_net.verdict, Verdict::Pix);
        assert!(res_net.total_tax_paid > Decimal::ZERO);
        assert!(res_net.present_value_advantage < res_gross.present_value_advantage);
    }

    #[test]
    fn regressive_ir_brackets_match_receita_federal() {
        assert_eq!(regressive_ir_rate(1), dec!(0.225));
        assert_eq!(regressive_ir_rate(6), dec!(0.225));
        assert_eq!(regressive_ir_rate(7), dec!(0.200));
        assert_eq!(regressive_ir_rate(12), dec!(0.200));
        assert_eq!(regressive_ir_rate(13), dec!(0.175));
        assert_eq!(regressive_ir_rate(24), dec!(0.175));
        assert_eq!(regressive_ir_rate(25), dec!(0.150));
    }

    #[test]
    fn validates_domain_bounds() {
        assert_eq!(
            calculate(&make_input(dec!(0), dec!(5), 3, dec!(0.85), dec!(1))),
            Err(CalcError::InvalidTotalValue)
        );
        assert_eq!(
            calculate(&make_input(dec!(1000), dec!(100), 3, dec!(0.85), dec!(1))),
            Err(CalcError::InvalidPixDiscount)
        );
        assert_eq!(
            calculate(&make_input(dec!(1000), dec!(5), 121, dec!(0.85), dec!(1))),
            Err(CalcError::InvalidInstallments)
        );
        assert_eq!(
            calculate(&make_input(dec!(1000), dec!(5), 3, dec!(51), dec!(1))),
            Err(CalcError::InvalidMonthlyRate)
        );
        assert_eq!(
            calculate(&make_input(dec!(1000), dec!(5), 3, dec!(0.85), dec!(51))),
            Err(CalcError::InvalidCashback)
        );
        assert_eq!(
            monthly_from_annual_pct(dec!(201)),
            Err(CalcError::InvalidAnnualRate)
        );
    }

    #[test]
    fn formats_pt_br_currency_and_pct() {
        assert_eq!(format_brl(dec!(1234.56)), "R$ 1.234,56");
        assert_eq!(format_brl(dec!(-73.41)), "-R$ 73,41");
        assert_eq!(format_signed_brl(dec!(34.75)), "+ R$ 34,75");
        assert_eq!(format_signed_brl(dec!(-73.41)), "- R$ 73,41");
        assert_eq!(format_signed_brl(dec!(0)), "R$ 0,00");
        assert_eq!(format_pct(dec!(5.48)), "5,48%");
    }

    proptest! {
        #[test]
        fn higher_pix_discount_never_helps_card(
            total_cents in 100i64..100_000_000,
            d1_bps in 0i64..5000,
            delta_bps in 0i64..4900,
            n in 1u16..=60,
            rate_bps in 0i64..300,
            cb_bps in 0i64..500,
        ) {
            let total = Decimal::new(total_cents, 2);
            let d1 = Decimal::new(d1_bps, 2);
            let d2 = Decimal::new(d1_bps + delta_bps, 2);
            let rate = Decimal::new(rate_bps, 2);
            let cb = Decimal::new(cb_bps, 2);

            let r1 = calculate(&make_input(total, d1, n, rate, cb)).unwrap();
            let r2 = calculate(&make_input(total, d2, n, rate, cb)).unwrap();
            prop_assert!(r2.present_value_advantage <= r1.present_value_advantage);
        }

        #[test]
        fn higher_rate_or_cashback_never_helps_pix(
            total_cents in 100i64..100_000_000,
            d_bps in 0i64..5000,
            n in 1u16..=60,
            r1_bps in 0i64..200,
            dr_bps in 0i64..200,
            cb1_bps in 0i64..300,
            dcb_bps in 0i64..300,
        ) {
            let total = Decimal::new(total_cents, 2);
            let d = Decimal::new(d_bps, 2);
            let r1 = Decimal::new(r1_bps, 2);
            let r2 = Decimal::new(r1_bps + dr_bps, 2);
            let cb1 = Decimal::new(cb1_bps, 2);
            let cb2 = Decimal::new(cb1_bps + dcb_bps, 2);

            let base = calculate(&make_input(total, d, n, r1, cb1)).unwrap();
            let better = calculate(&make_input(total, d, n, r2, cb2)).unwrap();
            prop_assert!(better.present_value_advantage >= base.present_value_advantage);
        }

        #[test]
        fn regressive_ir_never_increases_card_advantage(
            total_cents in 100i64..100_000_000,
            d_bps in 0i64..5000,
            n in 1u16..=60,
            r_bps in 0i64..300,
            cb_bps in 0i64..500,
        ) {
            let mut no_ir = make_input(
                Decimal::new(total_cents, 2),
                Decimal::new(d_bps, 2),
                n,
                Decimal::new(r_bps, 2),
                Decimal::new(cb_bps, 2),
            );
            no_ir.tax_policy = TaxPolicy::None;
            let mut with_ir = no_ir.clone();
            with_ir.tax_policy = TaxPolicy::RegressiveIr;

            let r_no_ir = calculate(&no_ir).unwrap();
            let r_with_ir = calculate(&with_ir).unwrap();
            prop_assert!(r_with_ir.present_value_advantage <= r_no_ir.present_value_advantage);
        }

        #[test]
        fn never_panics_within_domain(
            total_cents in 1i64..1_000_000_000,
            d_bps in 0i64..9999,
            n in 1u16..=120,
            r_bps in 0i64..5000,
            cb_bps in 0i64..5000,
        ) {
            let input = make_input(
                Decimal::new(total_cents, 2),
                Decimal::new(d_bps, 2),
                n,
                Decimal::new(r_bps, 2),
                Decimal::new(cb_bps, 2),
            );
            let _ = calculate(&input);
        }
    }
}
