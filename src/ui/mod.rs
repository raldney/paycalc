use ratatui::layout::{Constraint, Direction, Layout, Rect};
use ratatui::style::{Color, Modifier, Style};
use ratatui::text::{Line, Span};
use ratatui::widgets::{Block, Borders, Paragraph, Wrap};
use ratatui::Frame;
use rust_decimal::Decimal;

use crate::app::{App, CalcState, Field};
use crate::domain::{
    self, format_brl, format_pct, format_signed_brl, CalculationResult, RateBasis, Verdict,
};

const SPLIT_MIN_WIDTH: u16 = 76;
const CHART_MIN_HEIGHT: u16 = 16;

#[derive(Debug, Clone, Copy)]
struct Palette {
    accent: Color,
    card: Color,
    pix: Color,
    tie: Color,
    muted: Color,
    error: Color,
}

impl Palette {
    fn from_env() -> Self {
        Self::new(std::env::var_os("NO_COLOR").is_some())
    }

    fn new(no_color: bool) -> Self {
        if no_color {
            Self {
                accent: Color::Reset,
                card: Color::Reset,
                pix: Color::Reset,
                tie: Color::Reset,
                muted: Color::Reset,
                error: Color::Reset,
            }
        } else {
            Self {
                accent: Color::Cyan,
                card: Color::Green,
                pix: Color::Yellow,
                tie: Color::Blue,
                muted: Color::DarkGray,
                error: Color::Red,
            }
        }
    }
}

pub fn render(frame: &mut Frame, app: &App) {
    render_with_palette(frame, app, Palette::from_env());
}

fn render_with_palette(frame: &mut Frame, app: &App, palette: Palette) {
    let area = frame.area();
    if area.width < 12 || area.height < 6 {
        let msg = Paragraph::new("Terminal muito pequeno")
            .style(Style::default().fg(palette.error));
        frame.render_widget(msg, area);
        return;
    }

    let root = Layout::default()
        .direction(Direction::Vertical)
        .constraints([Constraint::Min(5), Constraint::Length(1)])
        .split(area);

    let main_area = root[0];
    let footer_area = root[1];

    let (inputs_area, results_area) = if main_area.width >= SPLIT_MIN_WIDTH {
        let cols = Layout::default()
            .direction(Direction::Horizontal)
            .constraints([Constraint::Percentage(44), Constraint::Percentage(56)])
            .split(main_area);
        (cols[0], cols[1])
    } else {
        let rows = Layout::default()
            .direction(Direction::Vertical)
            .constraints([Constraint::Length(11), Constraint::Min(5)])
            .split(main_area);
        (rows[0], rows[1])
    };

    render_inputs(frame, app, inputs_area, palette);
    render_results(frame, app, results_area, main_area.height >= CHART_MIN_HEIGHT, palette);
    render_footer(frame, app, footer_area, palette);
}

fn render_inputs(frame: &mut Frame, app: &App, area: Rect, palette: Palette) {
    let title = match app.active_profile_name() {
        Some(name) => format!(" PayCalc TUI [{name}] "),
        None => " PayCalc TUI ".to_string(),
    };
    let block = Block::default()
        .title(title)
        .borders(Borders::ALL)
        .border_style(Style::default().fg(palette.accent));
    let inner = block.inner(area);
    frame.render_widget(block, area);

    if inner.width < 4 || inner.height < 1 {
        return;
    }

    let label_width = 20usize;
    let field_width = usize::from(inner.width).saturating_sub(label_width + 5).max(6);

    let mut lines: Vec<Line<'static>> = Vec::with_capacity(9);
    let mut cursor_pos: Option<(u16, u16)> = None;

    for field in Field::ALL {
        let is_focused = app.focused == field;
        let marker = if is_focused { "▸ " } else { "  " };
        let value = app.buffer(field);
        let padded = format!("{value:<field_width$}");

        let label_style = if is_focused {
            Style::default()
                .fg(palette.accent)
                .add_modifier(Modifier::BOLD)
        } else {
            Style::default()
        };

        let box_style = if is_focused {
            Style::default()
                .fg(palette.accent)
                .add_modifier(Modifier::BOLD)
        } else {
            Style::default().fg(palette.muted)
        };

        let row_idx = lines.len();
        if is_focused {
            let cursor_col = app.cursor(field).min(field_width);
            let x = inner
                .x
                .saturating_add(2)
                .saturating_add(label_width as u16)
                .saturating_add(2)
                .saturating_add(cursor_col as u16);
            let y = inner.y.saturating_add(row_idx as u16);
            if x < inner.x.saturating_add(inner.width) && y < inner.y.saturating_add(inner.height) {
                cursor_pos = Some((x, y));
            }
        }

        lines.push(Line::from(vec![
            Span::styled(marker.to_string(), label_style),
            Span::styled(format!("{:<label_width$}", field.label(app.rate_basis)), label_style),
            Span::styled("[ ", box_style),
            Span::styled(padded, if is_focused { label_style } else { Style::default() }),
            Span::styled(" ]", box_style),
        ]));

        if field == Field::Rate {
            if let Some(hint) = app.implied_companion_rate() {
                lines.push(Line::from(Span::styled(
                    format!("    {hint}"),
                    Style::default().fg(palette.muted),
                )));
            }
        }
    }

    lines.push(Line::from(""));
    let ir_line = match (app.rate_basis, app.apply_ir) {
        (RateBasis::AnnualGross, true) => Line::from(vec![
            Span::styled("  [x] ", Style::default().fg(palette.accent).add_modifier(Modifier::BOLD)),
            Span::raw("Descontar IR Regressivo "),
            Span::styled("(Ctrl+T)", Style::default().fg(palette.muted)),
        ]),
        (RateBasis::AnnualGross, false) => Line::from(vec![
            Span::styled("  [ ] ", Style::default().fg(palette.muted)),
            Span::raw("Descontar IR Regressivo "),
            Span::styled("(Ctrl+T)", Style::default().fg(palette.muted)),
        ]),
        (RateBasis::MonthlyNet, _) => Line::from(Span::styled(
            "  [ ] IR já descontado (Ctrl+M: a.a.)",
            Style::default().fg(palette.muted),
        )),
    };
    lines.push(ir_line);

    let widget = Paragraph::new(lines);
    frame.render_widget(widget, inner);

    if let Some((x, y)) = cursor_pos {
        frame.set_cursor_position((x, y));
    }
}

fn render_results(
    frame: &mut Frame,
    app: &App,
    area: Rect,
    show_chart: bool,
    palette: Palette,
) {
    let block = Block::default()
        .title(" Veredito & Projeção ")
        .borders(Borders::ALL)
        .border_style(Style::default().fg(palette.muted));
    let inner = block.inner(area);
    frame.render_widget(block, area);

    if inner.width < 4 || inner.height < 1 {
        return;
    }

    match &app.calc_state {
        CalcState::Incomplete => {
            let lines = vec![
                Line::from(Span::styled(
                    "Preencha Valor Total, Desconto Pix e Parcelas.",
                    Style::default().fg(palette.muted),
                )),
                Line::from(""),
                Line::from(Span::styled(
                    "Cálculo atualizado em tempo real a cada tecla.",
                    Style::default().fg(palette.muted),
                )),
            ];
            frame.render_widget(Paragraph::new(lines).wrap(Wrap { trim: true }), inner);
        }
        CalcState::Invalid(msg) => {
            let lines = vec![
                Line::from(Span::styled(
                    "[ ENTRADA INVÁLIDA ]",
                    Style::default()
                        .fg(palette.error)
                        .add_modifier(Modifier::BOLD),
                )),
                Line::from(""),
                Line::from(Span::styled(
                    msg.clone(),
                    Style::default().fg(palette.error),
                )),
            ];
            frame.render_widget(Paragraph::new(lines).wrap(Wrap { trim: true }), inner);
        }
        CalcState::Ready(res) => {
            render_ready_results(frame, res, app.scroll_offset, inner, show_chart, palette);
        }
    }
}

fn render_ready_results(
    frame: &mut Frame,
    res: &CalculationResult,
    scroll_offset: usize,
    inner: Rect,
    show_chart: bool,
    palette: Palette,
) {
    let (verdict_text, verdict_color) = match res.verdict {
        Verdict::Card => ("[ COMPRE NO CARTÃO ]", palette.card),
        Verdict::Pix => ("[ PAGUE NO PIX ]", palette.pix),
        Verdict::Tie => ("[ EMPATE — PREFIRA PIX ]", palette.tie),
    };

    let n = res.monthly_ledger.len();
    let break_even_pix_value = res.card_present_value;

    let mut lines: Vec<Line<'static>> = vec![
        Line::from(vec![
            Span::raw("Veredito: "),
            Span::styled(
                verdict_text.to_string(),
                Style::default()
                    .fg(verdict_color)
                    .add_modifier(Modifier::BOLD),
            ),
        ]),
        Line::from(""),
        Line::from(vec![
            Span::styled("Vantagem Hoje (VP):   ", Style::default().fg(palette.muted)),
            Span::styled(
                format_signed_brl(res.present_value_advantage),
                Style::default()
                    .fg(verdict_color)
                    .add_modifier(Modifier::BOLD),
            ),
        ]),
        Line::from(vec![
            Span::styled(
                format!("Saldo Final (VF M{n:02}): "),
                Style::default().fg(palette.muted),
            ),
            Span::raw(format_signed_brl(res.future_value_balance)),
        ]),
        Line::from(vec![
            Span::styled("Pix p/ Empatar:       ", Style::default().fg(palette.muted)),
            Span::raw(format!(
                "{} ({})",
                format_pct(res.break_even_pix_discount_pct),
                format_brl(break_even_pix_value)
            )),
        ]),
        Line::from(vec![
            Span::styled("Cashback do Cartão:   ", Style::default().fg(palette.muted)),
            Span::raw(format_brl(res.total_cashback)),
        ]),
    ];

    if res.total_tax_paid > Decimal::ZERO {
        lines.push(Line::from(vec![
            Span::styled("IR Regressivo Est.:   ", Style::default().fg(palette.muted)),
            Span::raw(format_brl(res.total_tax_paid)),
        ]));
    }

    let used_rows = lines.len();
    let remaining_rows = usize::from(inner.height).saturating_sub(used_rows);

    if show_chart && remaining_rows >= 3 {
        let chart_rows = remaining_rows.saturating_sub(2);
        let max_offset = n.saturating_sub(chart_rows);
        let start = scroll_offset.min(max_offset);
        let end = (start + chart_rows).min(n);

        lines.push(Line::from(""));
        lines.push(Line::from(Span::styled(
            format!("Evolução do Saldo (M{:02}–M{:02} de {n}):", start + 1, end),
            Style::default().fg(palette.muted),
        )));

        let max_abs = res
            .monthly_ledger
            .iter()
            .map(|s| s.ending_balance.abs())
            .max()
            .unwrap_or(Decimal::ONE)
            .max(Decimal::ONE);

        let has_negative = res
            .monthly_ledger
            .iter()
            .any(|s| s.ending_balance.is_sign_negative() && !s.ending_balance.is_zero());

        let bar_budget = usize::from(inner.width).saturating_sub(24).clamp(6, 28);

        for snap in &res.monthly_ledger[start..end] {
            let val = domain::round_currency(snap.ending_balance);
            let bar_line = build_bar_line(
                snap.month,
                val,
                max_abs,
                bar_budget,
                has_negative,
                palette,
            );
            lines.push(bar_line);
        }
    }

    frame.render_widget(Paragraph::new(lines), inner);
}

fn build_bar_line(
    month: u16,
    value: Decimal,
    max_abs: Decimal,
    bar_budget: usize,
    diverging: bool,
    palette: Palette,
) -> Line<'static> {
    let ratio = (value.abs() / max_abs)
        .min(Decimal::ONE)
        .max(Decimal::ZERO);

    if diverging {
        let half = (bar_budget / 2).max(3);
        let len = scaled_len(ratio, half, !value.is_zero());
        if value.is_sign_negative() && !value.is_zero() {
            let pad = " ".repeat(half.saturating_sub(len));
            let neg = "▓".repeat(len);
            let right_pad = " ".repeat(half);
            Line::from(vec![
                Span::styled(format!("M{month:02} "), Style::default().fg(palette.muted)),
                Span::raw(pad),
                Span::styled(neg, Style::default().fg(palette.pix)),
                Span::styled("│", Style::default().fg(palette.muted)),
                Span::raw(right_pad),
                Span::raw(format!(" ({})", format_brl(value))),
            ])
        } else {
            let left_pad = " ".repeat(half);
            let pos = "█".repeat(len);
            let pad = " ".repeat(half.saturating_sub(len));
            Line::from(vec![
                Span::styled(format!("M{month:02} "), Style::default().fg(palette.muted)),
                Span::raw(left_pad),
                Span::styled("│", Style::default().fg(palette.muted)),
                Span::styled(pos, Style::default().fg(palette.card)),
                Span::raw(pad),
                Span::raw(format!(" ({})", format_brl(value))),
            ])
        }
    } else {
        let len = scaled_len(ratio, bar_budget, !value.is_zero());
        let pos = "█".repeat(len);
        let pad = " ".repeat(bar_budget.saturating_sub(len));
        Line::from(vec![
            Span::styled(format!("M{month:02} "), Style::default().fg(palette.muted)),
            Span::styled("│", Style::default().fg(palette.muted)),
            Span::styled(pos, Style::default().fg(palette.card)),
            Span::raw(pad),
            Span::raw(format!(" ({})", format_brl(value))),
        ])
    }
}

fn scaled_len(ratio: Decimal, max_len: usize, non_zero: bool) -> usize {
    let scaled = ratio * Decimal::from(max_len);
    let rounded: usize = domain::round_currency(scaled)
        .trunc()
        .try_into()
        .unwrap_or(0);
    if non_zero && rounded == 0 {
        1
    } else {
        rounded.min(max_len)
    }
}

fn render_footer(frame: &mut Frame, app: &App, area: Rect, palette: Palette) {
    let has_profiles = !app.profiles().is_empty();
    let text = match (area.width >= 96, has_profiles) {
        (true, true) => {
            "↑↓/Tab: nav • Ctrl+T: IR • Ctrl+M: a.a./a.m. • Ctrl+P: perfil • Ctrl+R: limpar • Esc: sair"
        }
        (false, true) => "↑↓/Tab • ^T:IR • ^M:modo • ^P:perfil • ^R:limpar • Esc:sair",
        (true, false) => {
            "↑↓/Tab/Enter: nav • PgUp/Dn: rolar • Ctrl+T: IR • Ctrl+M: a.a./a.m. • Ctrl+R: limpar • Esc: sair"
        }
        (false, false) => "↑↓/Tab • ^T:IR • ^M:a.a./a.m. • ^R:limpar • Esc:sair",
    };
    let footer = Paragraph::new(text).style(Style::default().fg(palette.muted));
    frame.render_widget(footer, area);
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::app::Action;
    use ratatui::backend::TestBackend;
    use ratatui::Terminal;

    fn render_to_string(app: &App, width: u16, height: u16) -> String {
        let backend = TestBackend::new(width, height);
        let mut terminal = Terminal::new(backend).unwrap();
        terminal
            .draw(|f| render_with_palette(f, app, Palette::new(true)))
            .unwrap();
        let buf = terminal.backend().buffer();
        let mut out = String::new();
        for y in 0..height {
            for x in 0..width {
                out.push_str(buf[(x, y)].symbol());
            }
            out.push('\n');
        }
        out
    }

    #[test]
    fn renders_80x24_card_wins_with_ir_and_cashback() {
        let mut app = App::new();
        app.handle(Action::Paste("1000".into()));
        app.handle(Action::NextField);
        app.handle(Action::Paste("2".into()));
        app.handle(Action::NextField);
        app.handle(Action::Paste("10".into()));

        let screen = render_to_string(&app, 80, 24);
        assert!(screen.contains("COMPRE NO CARTÃO"));
        assert!(screen.contains("R$ 10,00"));
        assert!(screen.contains("IR Regressivo Est."));
        assert!(screen.contains("[x] Descontar IR Regressivo"));
    }

    #[test]
    fn renders_narrow_50x20_stacked_layout() {
        let mut app = App::new();
        app.handle(Action::Paste("1000".into()));
        app.handle(Action::NextField);
        app.handle(Action::Paste("10".into()));
        app.handle(Action::NextField);
        app.handle(Action::Paste("3".into()));

        let screen = render_to_string(&app, 50, 20);
        assert!(screen.contains("PAGUE NO PIX"));
    }

    #[test]
    fn renders_120x40_with_24x_and_negative_bars() {
        let mut app = App::new();
        app.handle(Action::Paste("1000".into()));
        app.handle(Action::NextField);
        app.handle(Action::Paste("20".into()));
        app.handle(Action::NextField);
        app.handle(Action::Paste("24".into()));

        let screen = render_to_string(&app, 120, 40);
        assert!(screen.contains("PAGUE NO PIX"));
        assert!(screen.contains("▓"));
        assert!(screen.contains("M24"));
    }

    #[test]
    fn renders_tiny_viewport_without_panic() {
        let app = App::new();
        let _ = render_to_string(&app, 30, 10);
        let _ = render_to_string(&app, 10, 4);
    }
}
