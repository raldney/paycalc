use std::io;
use std::num::NonZeroU16;
use std::process::ExitCode;

use clap::Parser;
use crossterm::event::{
    self, DisableBracketedPaste, EnableBracketedPaste, Event, KeyCode, KeyEvent, KeyEventKind,
    KeyModifiers,
};
use crossterm::execute;
use rust_decimal::Decimal;
use serde::Serialize;

use paycalc::app::{parse_pt_br_decimal, Action, App};
use paycalc::config::{
    self, AppConfig, ResolvedProfile, DEFAULT_ANNUAL_CDI_PCT, DEFAULT_CASHBACK_PCT,
};
use paycalc::domain::{
    self, format_brl, format_pct, format_signed_brl, round_currency, CalculationInput,
    CalculationResult, RateBasis, TaxPolicy, Verdict,
};
use paycalc::ui;

#[derive(Debug, Parser)]
#[command(
    name = "paycalc",
    version,
    about = "Calculadora Pix vs. Cartão + CDI + IR Regressivo + Cashback (TUI e CLI)"
)]
struct Cli {
    /// Valor total da compra em R$ (ativa o modo CLI one-shot)
    #[arg(long)]
    total: Option<String>,

    /// Desconto à vista no Pix em % (padrão: 0 no modo CLI)
    #[arg(long)]
    pix: Option<String>,

    /// Número de parcelas (1 a 120)
    #[arg(short = 'n', long)]
    parcelas: Option<u16>,

    /// CDI bruto anual em % a.a. (padrão V2.0: 14,25% a.a. com IR Regressivo)
    #[arg(long = "cdi-aa")]
    cdi_aa: Option<String>,

    /// Rendimento líquido mensal em % a.m. (modo legado V1; desativa IR por padrão)
    #[arg(long)]
    cdi: Option<String>,

    /// Cashback do cartão em % (sobrescreve perfil/padrão)
    #[arg(long)]
    cashback: Option<String>,

    /// Força aplicação da tabela regressiva de IR (22,5% a 15%)
    #[arg(long, conflicts_with = "no_ir")]
    ir: bool,

    /// Desativa IR Regressivo (ex.: LCI/LCA isenta)
    #[arg(long = "no-ir", conflicts_with = "ir")]
    no_ir: bool,

    /// Nome do perfil definido em config.toml
    #[arg(short = 'p', long)]
    profile: Option<String>,

    /// Saída em JSON (apenas no modo CLI one-shot)
    #[arg(long)]
    json: bool,

    /// Lista os perfis carregados do arquivo de configuração
    #[arg(long)]
    list_profiles: bool,
}

#[derive(Debug, Serialize)]
struct JsonOutput<'a> {
    verdict: &'static str,
    profile: Option<&'a str>,
    tax_policy: &'static str,
    pix_outflow: String,
    installment_value: String,
    total_cashback: String,
    total_tax_paid: String,
    card_present_value: String,
    present_value_advantage: String,
    future_value_balance: String,
    break_even_pix_discount_pct: String,
    monthly_ledger: Vec<JsonMonth>,
}

#[derive(Debug, Serialize)]
struct JsonMonth {
    month: u16,
    starting_balance: String,
    yield_earned: String,
    tax_paid: String,
    installment_paid: String,
    cashback_earned: String,
    ending_balance: String,
}

fn main() -> ExitCode {
    let cli = Cli::parse();

    let cfg = match config::load_default_config() {
        Ok(c) => c,
        Err(err) => {
            eprintln!("Erro de configuração: {err}");
            return ExitCode::FAILURE;
        }
    };

    if cli.list_profiles {
        print_profiles(&cfg);
        return ExitCode::SUCCESS;
    }

    let resolved_profile = match cfg.resolve_profile(cli.profile.as_deref()) {
        Ok(p) => p,
        Err(err) => {
            eprintln!("Erro de perfil: {err}");
            return ExitCode::FAILURE;
        }
    };

    if cli.total.is_some() || cli.parcelas.is_some() || cli.pix.is_some() || cli.json {
        return match run_cli(&cli, resolved_profile.as_ref()) {
            Ok(()) => ExitCode::SUCCESS,
            Err(msg) => {
                eprintln!("Erro: {msg}");
                ExitCode::FAILURE
            }
        };
    }

    let active_name = resolved_profile.as_ref().map(|p| p.name.as_str());
    if let Err(err) = run_tui(cfg.profiles, active_name) {
        eprintln!("Erro no terminal: {err}");
        return ExitCode::FAILURE;
    }

    ExitCode::SUCCESS
}

fn print_profiles(cfg: &AppConfig) {
    match config::default_config_path() {
        Some(path) => println!("Arquivo de configuração: {}", path.display()),
        None => println!("Arquivo de configuração: (não resolvido)"),
    }
    if cfg.profiles.is_empty() {
        println!("Nenhum perfil configurado.");
        return;
    }
    for p in &cfg.profiles {
        let is_default = cfg.default_profile.as_deref() == Some(p.name.as_str());
        let marker = if is_default { " (padrão)" } else { "" };
        let basis = match p.rate_basis {
            RateBasis::AnnualGross => "a.a.",
            RateBasis::MonthlyNet => "a.m. líq.",
        };
        let ir = if p.apply_ir { "IR: sim" } else { "IR: não" };
        println!(
            "- {}{marker}: {} {basis} | {ir} | cashback {}",
            p.name,
            format_pct(p.rate_pct),
            format_pct(p.cashback_pct)
        );
    }
}

fn run_cli(cli: &Cli, profile: Option<&ResolvedProfile>) -> Result<(), String> {
    let total_raw = cli
        .total
        .as_deref()
        .ok_or_else(|| "Informe --total <VALOR> no modo CLI".to_string())?;
    let total_value = parse_pt_br_decimal(total_raw)
        .map_err(|e| format!("--total inválido ('{total_raw}'): {e}"))?;

    let pix_raw = cli.pix.as_deref().unwrap_or("0");
    let pix_discount_pct = parse_pt_br_decimal(pix_raw)
        .map_err(|e| format!("--pix inválido ('{pix_raw}'): {e}"))?;

    let parcelas_raw = cli
        .parcelas
        .ok_or_else(|| "Informe --parcelas <N> (1 a 120) no modo CLI".to_string())?;
    let installments = NonZeroU16::new(parcelas_raw)
        .ok_or_else(|| "--parcelas deve estar entre 1 e 120".to_string())?;

    let cashback_pct = match cli.cashback.as_deref() {
        Some(raw) => parse_pt_br_decimal(raw)
            .map_err(|e| format!("--cashback inválido ('{raw}'): {e}"))?,
        None => profile
            .map(|p| p.cashback_pct)
            .unwrap_or(DEFAULT_CASHBACK_PCT),
    };

    let (input, tax_policy) = if let Some(raw_aa) = cli.cdi_aa.as_deref() {
        let annual = parse_pt_br_decimal(raw_aa)
            .map_err(|e| format!("--cdi-aa inválido ('{raw_aa}'): {e}"))?;
        let policy = if cli.no_ir {
            TaxPolicy::None
        } else {
            TaxPolicy::RegressiveIr
        };
        let inp = CalculationInput::from_annual_cdi(
            total_value,
            pix_discount_pct,
            installments,
            annual,
            cashback_pct,
            policy,
        )
        .map_err(|e| e.to_string())?;
        (inp, policy)
    } else if let Some(raw_m) = cli.cdi.as_deref() {
        let monthly = parse_pt_br_decimal(raw_m)
            .map_err(|e| format!("--cdi inválido ('{raw_m}'): {e}"))?;
        let policy = if cli.ir {
            TaxPolicy::RegressiveIr
        } else {
            TaxPolicy::None
        };
        (
            CalculationInput {
                total_value,
                pix_discount_pct,
                installments,
                monthly_net_rate_pct: monthly,
                cashback_pct,
                tax_policy: policy,
            },
            policy,
        )
    } else if let Some(p) = profile {
        let apply_ir = if cli.ir {
            true
        } else if cli.no_ir {
            false
        } else {
            p.apply_ir
        };
        let policy = if apply_ir {
            TaxPolicy::RegressiveIr
        } else {
            TaxPolicy::None
        };
        let inp = match p.rate_basis {
            RateBasis::AnnualGross => CalculationInput::from_annual_cdi(
                total_value,
                pix_discount_pct,
                installments,
                p.rate_pct,
                cashback_pct,
                policy,
            )
            .map_err(|e| e.to_string())?,
            RateBasis::MonthlyNet => CalculationInput {
                total_value,
                pix_discount_pct,
                installments,
                monthly_net_rate_pct: p.rate_pct,
                cashback_pct,
                tax_policy: policy,
            },
        };
        (inp, policy)
    } else {
        let policy = if cli.no_ir {
            TaxPolicy::None
        } else {
            TaxPolicy::RegressiveIr
        };
        let inp = CalculationInput::from_annual_cdi(
            total_value,
            pix_discount_pct,
            installments,
            DEFAULT_ANNUAL_CDI_PCT,
            cashback_pct,
            policy,
        )
        .map_err(|e| e.to_string())?;
        (inp, policy)
    };

    let res = domain::calculate(&input).map_err(|e| e.to_string())?;

    if cli.json {
        print_json(&res, profile.map(|p| p.name.as_str()), tax_policy)?;
    } else {
        print_human(&res, profile.map(|p| p.name.as_str()));
    }

    Ok(())
}

fn print_human(res: &CalculationResult, profile: Option<&str>) {
    let verdict_label = match res.verdict {
        Verdict::Card => "COMPRE NO CARTÃO",
        Verdict::Pix => "PAGUE NO PIX",
        Verdict::Tie => "EMPATE — PREFIRA PIX",
    };
    let n = res.monthly_ledger.len();

    if let Some(name) = profile {
        println!("Perfil:               {name}");
    }
    println!("Veredito:             [ {verdict_label} ]");
    println!("Saída no Pix:         {}", format_brl(res.pix_outflow));
    println!(
        "Parcela ({n}x):        {}",
        format_brl(res.installment_value)
    );
    println!(
        "Cashback do Cartão:   {}",
        format_brl(res.total_cashback)
    );
    if res.total_tax_paid > Decimal::ZERO {
        println!(
            "IR Regressivo Est.:   {}",
            format_brl(res.total_tax_paid)
        );
    }
    println!(
        "Vantagem Hoje (VP):   {}",
        format_signed_brl(res.present_value_advantage)
    );
    println!(
        "Saldo Final (VF M{n:02}): {}",
        format_signed_brl(res.future_value_balance)
    );
    println!(
        "Pix p/ Empatar:       {} ({})",
        format_pct(res.break_even_pix_discount_pct),
        format_brl(res.card_present_value)
    );
}

fn print_json(
    res: &CalculationResult,
    profile: Option<&str>,
    tax_policy: TaxPolicy,
) -> Result<(), String> {
    let verdict = match res.verdict {
        Verdict::Card => "card",
        Verdict::Pix => "pix",
        Verdict::Tie => "tie",
    };
    let policy_str = match tax_policy {
        TaxPolicy::None => "none",
        TaxPolicy::RegressiveIr => "regressive_ir",
    };

    let output = JsonOutput {
        verdict,
        profile,
        tax_policy: policy_str,
        pix_outflow: format!("{:.2}", round_currency(res.pix_outflow)),
        installment_value: format!("{:.2}", round_currency(res.installment_value)),
        total_cashback: format!("{:.2}", round_currency(res.total_cashback)),
        total_tax_paid: format!("{:.2}", round_currency(res.total_tax_paid)),
        card_present_value: format!("{:.2}", round_currency(res.card_present_value)),
        present_value_advantage: format!("{:.2}", round_currency(res.present_value_advantage)),
        future_value_balance: format!("{:.2}", round_currency(res.future_value_balance)),
        break_even_pix_discount_pct: format!(
            "{:.2}",
            round_currency(res.break_even_pix_discount_pct)
        ),
        monthly_ledger: res
            .monthly_ledger
            .iter()
            .map(|s| JsonMonth {
                month: s.month,
                starting_balance: format!("{:.2}", round_currency(s.starting_balance)),
                yield_earned: format!("{:.2}", round_currency(s.yield_earned)),
                tax_paid: format!("{:.2}", round_currency(s.tax_paid)),
                installment_paid: format!("{:.2}", round_currency(s.installment_paid)),
                cashback_earned: format!("{:.2}", round_currency(s.cashback_earned)),
                ending_balance: format!("{:.2}", round_currency(s.ending_balance)),
            })
            .collect(),
    };

    let json = serde_json::to_string_pretty(&output).map_err(|e| e.to_string())?;
    println!("{json}");
    Ok(())
}

fn run_tui(profiles: Vec<ResolvedProfile>, active_profile: Option<&str>) -> io::Result<()> {
    let mut terminal = ratatui::init();
    let _ = execute!(io::stdout(), EnableBracketedPaste);

    let result = run_event_loop(&mut terminal, profiles, active_profile);

    let _ = execute!(io::stdout(), DisableBracketedPaste);
    ratatui::restore();
    result
}

fn run_event_loop(
    terminal: &mut ratatui::DefaultTerminal,
    profiles: Vec<ResolvedProfile>,
    active_profile: Option<&str>,
) -> io::Result<()> {
    let mut app = App::with_profiles(profiles, active_profile);
    terminal.draw(|frame| ui::render(frame, &app))?;

    loop {
        match event::read()? {
            Event::Key(key) => {
                if let Some(action) = map_key_event(key) {
                    app.handle(action);
                    if app.should_quit {
                        break;
                    }
                    terminal.draw(|frame| ui::render(frame, &app))?;
                }
            }
            Event::Paste(text) => {
                app.handle(Action::Paste(text));
                terminal.draw(|frame| ui::render(frame, &app))?;
            }
            Event::Resize(_, _) => {
                terminal.draw(|frame| ui::render(frame, &app))?;
            }
            _ => {}
        }
    }

    Ok(())
}

fn map_key_event(key: KeyEvent) -> Option<Action> {
    // Filter out KeyEventKind::Release (prevents double-input on Windows Win32 Console).
    if !matches!(key.kind, KeyEventKind::Press | KeyEventKind::Repeat) {
        return None;
    }

    let is_press = key.kind == KeyEventKind::Press;

    if key.modifiers.contains(KeyModifiers::CONTROL) {
        return match key.code {
            KeyCode::Char('c') | KeyCode::Char('q') if is_press => Some(Action::Quit),
            KeyCode::Char('r') if is_press => Some(Action::Reset),
            KeyCode::Char('p') if is_press => Some(Action::NextProfile),
            KeyCode::Char('t') if is_press => Some(Action::ToggleIr),
            KeyCode::Char('m') if is_press => Some(Action::ToggleRateBasis),
            _ => None,
        };
    }

    match key.code {
        KeyCode::Esc if is_press => Some(Action::Quit),
        KeyCode::Tab | KeyCode::Down => Some(Action::NextField),
        KeyCode::Enter if is_press => Some(Action::NextField),
        KeyCode::BackTab | KeyCode::Up => Some(Action::PrevField),
        KeyCode::Left => Some(Action::MoveLeft),
        KeyCode::Right => Some(Action::MoveRight),
        KeyCode::Home => Some(Action::MoveHome),
        KeyCode::End => Some(Action::MoveEnd),
        KeyCode::Backspace => Some(Action::Backspace),
        KeyCode::Delete => Some(Action::Delete),
        KeyCode::PageUp => Some(Action::ScrollUp),
        KeyCode::PageDown => Some(Action::ScrollDown),
        KeyCode::Char(c) if is_press => Some(Action::InsertChar(c)),
        _ => None,
    }
}
