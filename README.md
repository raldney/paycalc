# PayCalc TUI

> **Pix à vista com desconto ou Cartão parcelado sem juros + CDI + IR Regressivo + Cashback?**  
> Descubra o veredito exato no terminal em milissegundos — com precisão decimal absoluta e zero telemetria.

![Rust](https://img.shields.io/badge/Rust-2021-orange?logo=rust)
![Ratatui](https://img.shields.io/badge/TUI-Ratatui%200.30-00ADD8)
![Air-Gapped](https://img.shields.io/badge/Network-100%25%20Offline-brightgreen)
![Cross-Platform](https://img.shields.io/badge/Platform-Linux%20%7C%20Windows-blue)

---

## Preview

```text
┌─ PayCalc TUI [xp] ─────────────────────┬─ Veredito & Projeção ───────────────────────┐
│ ▸ Valor Total (R$)   [ 1000,00       ] │ Veredito: [ COMPRE NO CARTÃO ]              │
│   Desconto Pix (%)   [ 2,00          ] │                                             │
│   Parcelas (x)       [ 10            ] │ Vantagem Hoje (VP):   + R$ 35,78            │
│   CDI Bruto (% a.a.) [ 14,25         ] │ Saldo Final (VF M10): + R$ 39,04            │
│     ≈ 1,12% a.m. bruto                 │ Pix p/ Empatar:       5,58% (R$ 944,22)     │
│   Cashback (%)       [ 1,00          ] │ Cashback do Cartão:   R$ 10,00              │
│                                        │ IR Regressivo Est.:   R$ 13,83              │
│   [x] Descontar IR Regressivo (Ctrl+T) │                                             │
│                                        │ Evolução do Saldo (M01–M05 de 10):          │
│                                        │ M01 │████████████████ (R$ 889,53)           │
│                                        │ M02 │██████████████   (R$ 798,27)           │
│                                        │ M03 │████████████     (R$ 706,21)           │
├────────────────────────────────────────┴─────────────────────────────────────────────┤
│ ↑↓/Tab: nav • Ctrl+T: IR • Ctrl+M: a.a./a.m. • Ctrl+P: perfil • Ctrl+R: limpar • Esc │
└──────────────────────────────────────────────────────────────────────────────────────┘
```

---

## Principais Recursos

- **Precisão Financeira Absoluta:** 100% `rust_decimal` (zero `f32`/`f64`), aritmética `checked_*` sem panics e arredondamento comercial brasileiro (`MidpointAwayFromZero`).
- **IR Regressivo da Receita Federal (V2.0):** Conversão composta de CDI anual (`(1 + r_aa)^(1/12) - 1`) em `Decimal` puro + faixas regressivas automáticas (`22,5%` até 6m, `20%` 7–12m, `17,5%` 13–24m, `15%` >24m) com toggle `Ctrl+T` (ex.: CDB vs. LCI/LCA isenta).
- **Veredito Completo:** Exibe **Vantagem Hoje (VP)**, **Saldo Final (VF)**, **Desconto Pix de Equilíbrio (%)**, **Cashback do Cartão** e **IR Regressivo Estimado**.
- **TUI Reativa & Responsiva:** Loop 100% event-driven (`0%` CPU em idle, `< 2ms` por tecla), layout adaptativo (`>= 76` cols split / `< 76` cols empilhado), barras divergentes para saldos negativos, suporte a `NO_COLOR`, pt-BR (`,` e `.`) e `Paste` inteligente (`R$ 1.299,90` → `1299,90`).
- **Modo CLI One-Shot + `--json`:** Ideal para scripts, aliases e consultas instantâneas sem abrir a TUI.
- **Perfis de Cartão em TOML:** Alterne entre perfis pré-configurados (`Ctrl+P` na TUI ou `--profile` no CLI).
- **Air-Gapped por Design:** Zero chamadas HTTP, zero telemetria, zero crates de rede no `Cargo.lock`.

---

## Instalação & Build

### Pré-requisitos
- Rust toolchain (`rustc` / `cargo` stable)

### Compilar localmente

```bash
git clone https://github.com/raldney/paycalc.git
cd paycalc
cargo build --release
```

O binário otimizado (`LTO` + `strip`) será gerado em `target/release/paycalc`.

Opcionalmente, instale no seu `PATH`:

```bash
cargo install --path .
```

---

## Uso

### 1. TUI Interativa (padrão)

```bash
paycalc
# ou iniciando com um perfil específico:
paycalc --profile xp
```

| Atalho | Ação |
|---|---|
| `↑` / `↓` / `Tab` / `Shift+Tab` / `Enter` | Navegar entre campos |
| `←` / `→` / `Home` / `End` / `Backspace` / `Delete` | Editar valor no campo focado |
| `Ctrl+T` | Ligar/desligar **IR Regressivo** (no modo `% a.a.`) |
| `Ctrl+M` | Alternar taxa entre **CDI Bruto (% a.a.)** e **Rend. Líq. (% a.m.)** |
| `Ctrl+P` | Ciclar entre perfis do `config.toml` |
| `PgUp` / `PgDn` | Rolar evolução mensal (útil para 12x–120x) |
| `Ctrl+R` | Limpar campos e restaurar padrões |
| `Esc` / `Ctrl+C` / `Ctrl+Q` | Sair com restauração limpa do terminal |

---

### 2. Modo CLI One-Shot

```bash
# Exemplo com IR Regressivo (padrão: 14,25% a.a. + IR)
paycalc --total 1000 --pix 5 --parcelas 10 --cashback 0

# Mesmo cenário em aplicação isenta de IR (ex.: LCI/LCA)
paycalc --total 1000 --pix 5 --parcelas 10 --cashback 0 --no-ir

# Informando CDI anual customizado e saída em JSON
paycalc --total 1000 --pix 2 --parcelas 10 --cdi-aa 14,25 --cashback 1 --json

# Modo taxa líquida mensal direta (sem IR adicional)
paycalc --total 1000 --pix 2 --parcelas 10 --cdi 0,85 --cashback 1

# Listar perfis configurados
paycalc --list-profiles
```

---

## Perfis (`config.toml`)

O PayCalc resolve automaticamente o arquivo de configuração por sistema operacional:

- **Linux:** `~/.config/paycalc/config.toml`
- **Windows:** `%APPDATA%\paycalc\config\config.toml`
- **Override:** variável de ambiente `PAYCALC_CONFIG=/caminho/config.toml`

Exemplo de `config.toml`:

```toml
default_profile = "xp"

[profiles.xp]
annual_cdi_pct = "14,25"
apply_ir = true
cashback_pct = "1,00"

[profiles.lci]
annual_cdi_pct = "12,00"
apply_ir = false
cashback_pct = "1,50"

[profiles.liquido]
monthly_net_rate_pct = "0,85"
cashback_pct = "1,00"
```

---

## Motor Financeiro

Dadas as entradas $V_{\text{cheio}}$, desconto Pix $d$, parcelas $N$, taxa mensal bruta $r_m = (1 + r_{aa})^{1/12} - 1$ e cashback $cb$:

1. **Capital inicial (custo de oportunidade do Pix):**
   $$\text{Saldo}_0 = V_{\text{pix}} = V_{\text{cheio}} \cdot (1 - d)$$
2. **Fluxo mensal ($m = 1 \dots N$):**
   $$\text{Parcela} = \frac{V_{\text{cheio}}}{N}, \qquad \text{Cashback}_m = \text{Parcela} \cdot cb$$
   $$\text{IR}_m = \max(0,\; \text{Saldo}_{m-1} \cdot r_m) \cdot \text{alíquota}_{\text{IR}}(m)$$
   $$\text{Saldo}_m = \text{Saldo}_{m-1} + (\text{Saldo}_{m-1} \cdot r_m - \text{IR}_m) - \text{Parcela} + \text{Cashback}_m$$
3. **Valor Presente (VP) & Desconto de Equilíbrio:**
   $$\text{Vantagem Hoje (VP)} = V_{\text{pix}} - \text{VP}_{\text{cartão}}$$
   $$d_{\text{equilíbrio}} = \left(1 - \frac{\text{VP}_{\text{cartão}}}{V_{\text{cheio}}}\right) \cdot 100\%$$

---

## Arquitetura

```text
src/
├── domain/   # Motor financeiro puro (apenas rust_decimal; zero deps de TUI)
├── config/   # Leitura de perfis TOML cross-platform (directories)
├── app/      # Máquina de estados, parser pt-BR e ações semânticas
├── ui/       # Renderização stateless Ratatui (responsiva + NO_COLOR)
└── main.rs   # CLI (clap), lifecycle panic-safe do terminal e loop event-driven
```

## Testes e Qualidade

```bash
cargo test
cargo clippy --all-targets -- -D warnings
```

Inclui **Golden Test Cases** validados em `Decimal`, **property-based tests** (`proptest` de monotonicidade e fuzzing zero-panic), testes de parser pt-BR/TOML e **snapshots headless de UI** com `ratatui::backend::TestBackend`.

---

## Apoie o Projeto

O **PayCalc** é open-source e gratuito. Se a ferramenta economizou tempo ou dinheiro no seu checkout, considere apoiar o desenvolvimento:

- **GitHub Sponsors:** [![GitHub Sponsors](https://img.shields.io/badge/Sponsor-raldney-ea4aaa?logo=github-sponsors&logoColor=white)](https://github.com/sponsors/raldney)
- **Pix (Chave Aleatória):**
  ```text
  8b338dc2-162a-43bd-9363-028297b4acb5
  ```
