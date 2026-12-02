<p align="center">
  <img src="mobile/assets/icon.png" alt="PayCalc Logo" width="96" />
</p>

<h1 align="center">PayCalc</h1>

<p align="center">
  <strong>Pix à vista com desconto ou Cartão parcelado sem juros + CDI + IR Regressivo + Cashback?</strong><br/>
  Descubra o veredito exato em milissegundos no terminal (Rust) ou no celular (React Native) — com precisão decimal absoluta e 100% offline.
</p>

<p align="center">
  <a href="https://github.com/raldney/paycalc/actions/workflows/ci.yml"><img src="https://github.com/raldney/paycalc/actions/workflows/ci.yml/badge.svg" alt="CI" /></a>
  <a href="LICENSE"><img src="https://img.shields.io/badge/License-MIT-blue.svg" alt="License: MIT" /></a>
  <img src="https://img.shields.io/badge/Rust-2021-orange?logo=rust" alt="Rust" />
  <img src="https://img.shields.io/badge/TUI-Ratatui%200.30-00ADD8" alt="Ratatui" />
  <img src="https://img.shields.io/badge/Mobile-Expo%20%2F%20React%20Native-000020?logo=expo" alt="Expo" />
  <img src="https://img.shields.io/badge/Network-100%25%20Offline-brightgreen" alt="Offline" />
</p>

---

## Plataformas

| Interface | Stack | Ideal para | Precisão |
|---|---|---|---|
| **TUI Interativa** | Rust + Ratatui + Crossterm | Checkout rápido no desktop Linux/Windows/macOS | `rust_decimal` (28 dígitos) |
| **CLI One-Shot (`--json`)** | Rust + Clap | Scripts, aliases e automações | `rust_decimal` (28 dígitos) |
| **App Mobile** (`mobile/`) | React Native + Expo Router | Compras no celular (iOS, Android e Web) | `decimal.js` (paridade 100%) |

---

## Preview (TUI)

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

- **Precisão Financeira Absoluta:** 100% `rust_decimal` (Rust) e `decimal.js` (Mobile), zero `f32`/`f64`, aritmética segura sem panics e arredondamento comercial brasileiro (`MidpointAwayFromZero`).
- **IR Regressivo da Receita Federal:** Conversão composta de CDI anual (`(1 + r_aa)^(1/12) - 1`) + tabela regressiva automática (`22,5%` até 6m, `20%` 7–12m, `17,5%` 13–24m, `15%` >24m) com toggle para aplicações isentas (LCI/LCA).
- **Veredito Completo:** **Vantagem Hoje (VP)**, **Saldo Final (VF)**, **Desconto Pix de Equilíbrio (%)**, **Cashback do Cartão** e **IR Regressivo Estimado**.
- **Perfis de Cartão:** Suporte a perfis via `config.toml` no desktop e persistência local (`AsyncStorage`) no app mobile.
- **100% Offline & Air-Gapped:** Zero telemetria, zero chamadas HTTP e verificação automática de ausência de crates de rede no CI.

---

## Instalação & Uso — Terminal (Rust)

### Compilar localmente

```bash
git clone https://github.com/raldney/paycalc.git
cd paycalc
cargo build --release
# Opcional: instalar globalmente no PATH
cargo install --path .
```

### TUI Interativa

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
| `PgUp` / `PgDn` | Rolar evolução mensal (12x–120x) |
| `Ctrl+R` | Limpar campos e restaurar padrões |
| `Esc` / `Ctrl+C` / `Ctrl+Q` | Sair com restauração limpa do terminal |

### CLI One-Shot & JSON

```bash
# Padrão: 14,25% a.a. + IR Regressivo
paycalc --total 1000 --pix 5 --parcelas 10 --cashback 0

# Aplicação isenta de IR (LCI/LCA)
paycalc --total 1000 --pix 5 --parcelas 10 --cashback 0 --no-ir

# CDI anual customizado + saída JSON
paycalc --total 1000 --pix 2 --parcelas 10 --cdi-aa 14,25 --cashback 1 --json

# Taxa líquida mensal direta
paycalc --total 1000 --pix 2 --parcelas 10 --cdi 0,85 --cashback 1

# Listar perfis configurados
paycalc --list-profiles
```

### Perfis (`config.toml`)

- **Linux:** `~/.config/paycalc/config.toml`
- **Windows:** `%APPDATA%\paycalc\config\config.toml`
- **Override:** `PAYCALC_CONFIG=/caminho/config.toml`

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
```

---

## Instalação & Uso — App Mobile (`mobile/`)

O app mobile compartilha exatamente o mesmo motor matemático do binário Rust (verificado pelos mesmos Golden Tests), com tema claro/escuro automático, atalhos de parcelamento (`3x`/`6x`/`10x`/`12x`), evolução mês a mês virtualizada e perfis locais.

```bash
cd mobile
npm install --legacy-peer-deps
npx expo start
```

Para gerar o APK Android localmente (requer Android SDK + Java 17):

```bash
cd mobile
npx expo prebuild --platform android --clean
cd android && ./gradlew assembleRelease -PreactNativeArchitectures=arm64-v8a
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
paycalc/
├── src/                # CLI & TUI em Rust
│   ├── domain/         # Motor financeiro puro (apenas rust_decimal)
│   ├── config/         # Perfis TOML cross-platform (directories)
│   ├── app/            # Máquina de estados, parser pt-BR e ações
│   ├── ui/             # Renderização stateless Ratatui (responsiva + NO_COLOR)
│   └── main.rs         # CLI (clap), lifecycle panic-safe e loop event-driven
└── mobile/             # App iOS, Android e Web (Expo + React Native)
    ├── app/            # Rotas Expo Router (index, projection, profiles)
    └── src/            # Motor decimal.js, estado, tokens e componentes
```

## Testes e Qualidade

```bash
# Rust (unit, Golden Tests, proptest, UI TestBackend, Clippy)
cargo test && cargo clippy --all-targets -- -D warnings

# Mobile (TypeScript strict + Golden Tests Decimal)
cd mobile && npx tsc --noEmit && bun test
```

---

## Licença

Distribuído sob a licença **MIT**. Veja [LICENSE](LICENSE) para mais detalhes.

---

## Apoie o Projeto

O **PayCalc** é open-source e gratuito. Se a ferramenta economizou tempo ou dinheiro no seu checkout, considere apoiar o desenvolvimento:

- **GitHub Sponsors:** [![GitHub Sponsors](https://img.shields.io/badge/Sponsor-raldney-ea4aaa?logo=github-sponsors&logoColor=white)](https://github.com/sponsors/raldney)
- **Pix (Chave Aleatória):**
  ```text
  8b338dc2-162a-43bd-9363-028297b4acb5
  ```
