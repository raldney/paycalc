# Product Requirements Document (PRD): PayCalc TUI

- **Document Status:** v2.0 — Ready for Implementation (MVP)
- **Author:** Raldney Alves (Tech Lead)
- **Target Platform:** Cross-platform Desktop Terminal (Native Linux & Windows)
- **Tech Stack:** Rust, Ratatui, Crossterm, `rust_decimal`

---

## 1. Context & Problem Statement

No cenário financeiro brasileiro atual, consumidores enfrentam frequentemente o dilema no checkout de e-commerce: pagar à vista via Pix com desconto ou parcelar no cartão de crédito sem juros, mantendo o montante principal rendendo (CDI líquido) e acumulando cashback. O cálculo mental dessa operação é inviável no momento da compra devido à composição mensal dos juros e à amortização progressiva do saldo.

Usuários técnicos recorrem a planilhas complexas, lentas para abrir e desajeitadas para consultas rápidas durante o checkout no desktop. Precisamos de uma ferramenta ultrarrápida, acionada diretamente no terminal, que processe essas variáveis em tempo real e entregue um veredito inequívoco (**Pix**, **Cartão** ou **Empate**) em milissegundos.

---

## 2. Goals & Non-Goals

### Goals (MVP — V1)
1. **Decisão Imediata e Transparente:** Entregar o veredito claro (`[CARTÃO]`, `[PIX]` ou `[EMPATE]`), a **Vantagem Hoje (Valor Presente — VP)**, o **Saldo Final Projetado (Valor Futuro — VF)** e o **Desconto Pix de Equilíbrio (%)**.
2. **Fricção Zero:** Inicialização interna do binário (`init` até primeiro frame) em `< 50ms`, entrada direta sem troca de modos e cálculo reativo a cada tecla.
3. **Precisão Financeira Absoluta:** Zero flutuação de ponto flutuante (`rust_decimal` estrito, sem `f32`/`f64`), aritmética `checked_*` sem possibilidade de panic e arredondamento comercial padronizado (`MidpointAwayFromZero`).
4. **Ergonomia Keyboard-First & pt-BR:** Navegação fluida pelo teclado, aceitação de `,` e `.` como separador decimal, suporte a `Paste` (limpando `R$` e espaços) e formatação de saída em `pt-BR`.
5. **Segurança e Privacidade por Design:** 100% offline/air-gapped, sem telemetria e sem dependências de rede.

### Non-Goals & Simplificações Explícitas (MVP — V1)
- **Integração com APIs do Banco Central:** Taxa de rendimento é input manual no MVP (default `0,85% a.m.`, equivalente aproximado a 100% do CDI líquido de 22,5% de IR).
- **Cálculo automático de IR Regressivo e IOF:** No V1, o usuário informa a taxa **líquida mensal**; o cálculo automático sobre CDI bruto anual entra na V2.0 (evitando bitributação). Não há modelagem de IOF para resgates `< 30` dias.
- **Ciclo variável da fatura:** O motor assume vencimento da 1ª parcela em exatamente 30 dias após a compra (não modela "melhor dia de compra").
- **Inflação (IPCA), anuidade de cartão ou custo de oportunidade do limite de crédito.**
- **Uso mobile, sincronização em nuvem ou banco de dados persistente:** Utilitário desktop stateless.
- **Modo CLI headless/one-shot (`paycalc --total ...`):** Adiado para V1.1 (a arquitetura já nasce desacoplada para suportá-lo).

---

## 3. User Experience & TUI Layout

### Layout Responsivo
- **Largura `>= 76` colunas (padrão):** Split horizontal em dois painéis (Inputs à esquerda, Veredito & Projeção à direita) + barra fixa de atalhos no rodapé (1 linha).
- **Largura `< 76` colunas:** Empilhamento vertical (Inputs acima, Veredito abaixo).
- **Altura `< 16` linhas:** Oculta o gráfico de evolução primeiro, preservando Inputs, Veredito e rodapé funcionais.
- **Símbolos seguros:** Sem emojis de largura ambígua (ex.: `🏆`) para evitar desalinhamento de bordas no Windows ConHost/Terminal e tmux; usar apenas glifos ASCII/BMP de largura única (`▸`, `│`, `█`, `▓`).

### Wireframe (Exemplo real: R$ 1.000,00 | 2% Pix | 10x | 0,85% a.m. | 1% Cashback)

```text
┌─ PayCalc TUI ──────────────────────────┬─ Veredito & Projeção ───────────────────────┐
│                                        │                                             │
│ ▸ Valor Total (R$)   [ 1000,00       ] │  Veredito:  [ COMPRE NO CARTÃO ]            │
│   Desconto Pix (%)   [ 2,00          ] │                                             │
│   Parcelas (x)       [ 10            ] │  Vantagem Hoje (VP):   + R$ 34,75           │
│   Rend. Líq. (% a.m.)[ 0,85          ] │  Saldo Final (VF M10): + R$ 37,82           │
│     ≈ 10,69% a.a.                      │  Pix p/ Empatar:       5,48% (R$ 945,20)    │
│   Cashback (%)       [ 1,00          ] │                                             │
│                                        │  Evolução do Saldo (M1–M4 de 10):           │
│                                        │  M01 │████████████████ (R$ 889,33)          │
│                                        │  M02 │██████████████   (R$ 797,89)          │
│                                        │  M03 │████████████     (R$ 705,67)          │
│                                        │  M04 │██████████       (R$ 612,67)          │
│                                        │  ... │ (PgUp/PgDn para rolar)               │
│                                        │  M10 │█                (R$  37,82)          │
├────────────────────────────────────────┴─────────────────────────────────────────────┤
│ ↑↓/Tab/Enter: navegar • ←→/Bksp: editar • PgUp/PgDn: rolar • Ctrl+R: limpar • Esc: sair │
└──────────────────────────────────────────────────────────────────────────────────────┘
```

### Modelo de Interação (Sem Modalidade)
- **Entrada direta sempre ativa:** Não há divisão `Viewing` vs. `Editing`. O campo focado (`▸`) recebe digitação imediatamente com cursor real do terminal (`frame.set_cursor_position`).
- **Cálculo em tempo real:** Recalcula instantaneamente a cada evento de entrada válido (`Key` / `Paste`).
- **Atalhos obrigatórios:**
  - `↑` / `↓` / `Tab` / `Shift+Tab` / `Enter`: navegar entre campos.
  - `←` / `→` / `Home` / `End` / `Backspace` / `Delete`: editar texto no campo focado.
  - `PgUp` / `PgDn`: rolar a lista de evolução mensal quando `Parcelas` exceder a altura disponível.
  - `Ctrl+R`: restaurar campos para o estado inicial.
  - `Esc` / `Ctrl+C`: encerrar a aplicação com restauração limpa do terminal.
- **Tratamento de entrada pt-BR & Paste:**
  - Aceita `,` e `.` como separador decimal.
  - `Event::Paste` sanitiza `R$`, espaços e separadores de milhar (ex.: `R$ 1.299,90` → `1299,90`).
  - Exibe a taxa anual equivalente (`≈ X,XX% a.a.`) abaixo de `Rend. Líq. (% a.m.)` para evitar que o usuário digite a taxa anual no campo mensal.

### Estados do Painel Direito
1. **Incompleto:** Campos obrigatórios vazios → exibe instrução limpa sem números obsoletos.
2. **Erro de validação:** Valor inválido/fora dos limites → mensagem inline persistente no painel direito (sem panic, sem travar digitação).
3. **Cartão vence (`VP > 0`):** `[ COMPRE NO CARTÃO ]` + barras positivas (`│███`).
4. **Pix vence (`VP < 0`):** `[ PAGUE NO PIX ]` + barras divergentes ao redor do eixo zero (`▓▓▓│` para saldos negativos) com sinal `-R$` explícito.
5. **Empate (`VP == 0`):** `[ EMPATE — PREFIRA PIX ]`.

### Acessibilidade & Temas
- Respeitar a variável de ambiente `NO_COLOR`.
- Usar `Color::Reset` no fundo (compatível com terminais claros e escuros).
- Nunca depender apenas de cor: combinar cor com rótulos textuais (`[CARTÃO]` / `[PIX]`), sinais (`+` / `-`) e marcadores (`▸`, negrito/reverso).

---

## 4. Core Mechanics (The Math Engine)

### Variáveis e Limites de Domínio
| Campo | Símbolo | Tipo | Limites Válidos | Default |
|---|---|---|---|---|
| Valor Total (R$) | $V_{\text{cheio}}$ | `Decimal` | $(0,\; 10.000.000]$ | vazio |
| Desconto Pix (%) | $d$ | `Decimal` | $[0,\; 100)$ | vazio |
| Parcelas (x) | $N$ | `NonZeroU16` | $[1,\; 120]$ | vazio |
| Rend. Líquido (% a.m.) | $r$ | `Decimal` | $[0,\; 50]$ | `0,85` |
| Cashback (%) | $cb$ | `Decimal` | $[0,\; 50]$ | `1,00` |

### Fórmulas Oficiais
Sejam $d' = d / 100$, $r' = r / 100$ e $cb' = cb / 100$:

1. **Saída à vista (Pix) e Capital Inicial:**
   $$V_{\text{pix}} = V_{\text{cheio}} \cdot (1 - d')$$
   $$\text{Saldo}_0 = V_{\text{pix}}$$

2. **Parcela e Cashback Proporcional por Fatura:**
   $$\text{Parcela} = \frac{V_{\text{cheio}}}{N}, \qquad \text{Cashback}_m = \text{Parcela} \cdot cb'$$
   *(O cashback é creditado proporcionalmente em cada fatura mensal $m \in \{1, \dots, N\}$, refletindo o padrão das faturas brasileiras.)*

3. **Evolução Mensal do Saldo (Valor Futuro — VF):**
   Para cada mês $m = 1 \dots N$:
   $$\text{Rendimento}_m = \text{Saldo}_{m-1} \cdot r'$$
   $$\text{Saldo}_m = \text{Saldo}_{m-1} + \text{Rendimento}_m - \text{Parcela} + \text{Cashback}_m$$
   $$\text{VF} = \text{Saldo}_N$$
   *(Nota: se $\text{Saldo}_{m-1} < 0$, a capitalização à taxa $r'$ representa simetricamente o custo de oportunidade de sacar o déficit de outra reserva rendendo a mesma taxa líquida.)*

4. **Valor Presente (VP) e Desconto Pix de Equilíbrio:**
   $$\text{VP}_{\text{cartão}} = \sum_{m=1}^{N} \frac{\text{Parcela} - \text{Cashback}_m}{(1 + r')^m}$$
   $$\text{Vantagem Hoje (VP)} = V_{\text{pix}} - \text{VP}_{\text{cartão}}$$
   $$d_{\text{equilíbrio}} (\%) = \left(1 - \frac{\text{VP}_{\text{cartão}}}{V_{\text{cheio}}}\right) \cdot 100$$

5. **Critério de Veredito:**
   - $\text{VP} > 0,00 \Rightarrow$ **Cartão** é mais vantajoso.
   - $\text{VP} < 0,00 \Rightarrow$ **Pix** é mais vantajoso.
   - $\text{VP} = 0,00$ (após arredondamento para 2 casas) $\Rightarrow$ **Empate** (sugerir Pix pela liquidez imediata).

### Política de Precisão e Arredondamento
- Todos os cálculos intermediários mantêm precisão integral de 28 dígitos do `rust_decimal`.
- Toda aritmética utiliza operações seguras (`checked_add`, `checked_sub`, `checked_mul`, `checked_div`), retornando `Result<CalculationResult, CalcError>` — **zero panics**.
- Arredondamento para exibição (2 casas decimais) utiliza `RoundingStrategy::MidpointAwayFromZero` (padrão comercial brasileiro).

---

## 5. Technical Specifications

### Crate Selection & Feature Hygiene
- `ratatui` (`default-features = false, features = ["crossterm"]`)
- `crossterm` (síncrono apenas; sem `event-stream` e sem `tokio`)
- `rust_decimal` (`features = ["macros"]` para constantes `dec!`)
- `thiserror` (erros tipados no domínio)
- **Dev-dependencies:** `proptest` (testes de invariantes matemáticas)
- **Política Air-Gap:** Zero crates de rede no `Cargo.lock` (validado em CI).

### Arquitetura Modular (Single Crate, 3 Camadas Desacopladas)
- **`src/domain/`** — Motor financeiro puro (`rust_decimal` apenas, zero dependências de TUI).
  - `CalculationInput`, `CalculationResult`, `Verdict` (`Card | Pix | Tie`), `CalcError`.
  - `MonthSnapshot { month, starting_balance, yield_earned, installment_paid, cashback_earned, ending_balance }` — separa principal de `yield_earned` desde o V1 para plugar o IR Regressivo da V2.0 sem reescrever o motor.
- **`src/app/`** — Máquina de estados independente de terminal.
  - Buffers de texto, posição do cursor, `focused_field: Field`, scroll da projeção, erros de validação e `Option<CalculationResult>`.
  - Recebe enum semântico `Action` (nunca `crossterm::event::Event` diretamente).
- **`src/ui/`** — Renderização stateless `render(frame: &mut Frame, app: &App)`.
- **`src/main.rs`** — Shell fino: setup/teardown do terminal via `ratatui::init()` / `ratatui::restore()` (garantindo restauração do terminal em `panic` e `Ctrl+C`), filtro de `KeyEventKind::Press` (corrige bug de digitação duplicada no Windows) e loop de eventos.

### Performance & Event Loop
- **Event-Driven (Sem Polling 60Hz):** Loop bloqueante via `crossterm::event::read()`. Redesenha apenas em `Key`, `Paste` ou `Resize` → **0% CPU em idle**.
- **Latência por Evento:** `< 16ms` do evento até o flush do frame (meta real `< 2ms`).
- **Cold Start:** `< 50ms` em build `--release` (`lto = true`, `strip = true`), medido internamente do `main()` até o primeiro frame (excluindo varredura externa de antivírus do SO no Windows).

---

## 6. Verification & Acceptance Criteria

### Golden Test Cases (Domínio — Arredondamento `MidpointAwayFromZero`)
| Cenário | Entrada (`Valor`, `Pix%`, `N`, `Rend%`, `CB%`) | `V_pix` | `VP` | `VF` | `Equilíbrio` | Veredito |
|---|---|---|---|---|---|---|
| Cartão vence | `1000`, `2%`, `10x`, `0.85%`, `1%` | `980,00` | `+34,75` | `+37,82` | `5,48%` | `Card` |
| Pix vence | `1000`, `10%`, `3x`, `0.85%`, `1%` | `900,00` | `-73,41` | `-75,29` | `2,66%` | `Pix` |
| Parcela dízima (`100/3`) | `100`, `0%`, `3x`, `0.85%`, `0%` | `100,00` | `+1,68` | `+1,72` | `1,68%` | `Card` |
| Empate exato | `1000`, `0%`, `1x`, `0%`, `0%` | `1000,00` | `0,00` | `0,00` | `0,00%` | `Tie` |

### Suíte de Testes Obrigatória
1. **Property Tests (`proptest`):** Monotonicidade (aumentar desconto Pix nunca favorece Cartão; aumentar CDI ou cashback nunca favorece Pix) e fuzzing de entradas extremas garantindo zero panics.
2. **Testes de Parser & Estado (`app/`):** Vírgula/ponto, paste com `R$ 1.299,90`, backspace/cursor, limites inválidos (`0`, negativos, `> 120` parcelas).
3. **Snapshot Tests de UI (`ratatui::backend::TestBackend`):** Renderização sem panic em `80x24`, `50x20` e `120x40`, cobrindo `24x` parcelas e cenário Pix vence (barras negativas).
4. **Checks de Release:** `hyperfine` (`p95 < 50ms`) e verificação de ausência de crates de rede no `Cargo.lock`.

---

## 7. Security & Telemetry

Utilitário local 100% offline e air-gapped. Nenhuma chamada HTTP, nenhum socket de rede, nenhuma telemetria e nenhum dado persistido em disco no V1.

---

## 8. Roadmap & Distribution

- **V1.0 (MVP):** TUI interativa standalone com motor financeiro preciso (taxa líquida mensal), VP/VF, desconto de equilíbrio e suporte nativo Linux + Windows Terminal.
- **V1.1 (Profiles & One-Shot CLI):**
  - Perfis de cartões em arquivo TOML resolvido via crate `directories` (`~/.config/paycalc/config.toml` no Linux; `%APPDATA%\paycalc\config.toml` no Windows; override via `PAYCALC_CONFIG`).
  - Modo CLI rápido via `clap` (`paycalc --total 1000 --pix 5 --parcelas 10 [--json]`); sem argumentos abre a TUI.
- **V2.0 (CDI Bruto + IR Regressivo):**
  - Input de CDI bruto anual (`% a.a.`) com conversão composta `(1 + r_aa)^(1/12) - 1` e toggle `[x] Descontar IR Regressivo` (22,5% até 180d, 20% 181–360d, 17,5% 361–720d, 15% >720d) aplicado sobre `yield_earned` a cada resgate mensal.
- **Distribuição:** Binários stripped no GitHub Releases (`x86_64-unknown-linux-gnu`, `x86_64-pc-windows-msvc`), `PKGBUILD` no AUR (Arch Linux) e `cargo install`.
