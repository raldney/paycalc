# MOBILE-DESIGN.md - PayCalc Mobile

## App Read

```text
APP READ: personal fintech checkout utility for Brazilian consumers, calm precision-tool language, leaning StyleSheet tokens + native Expo Router stack chrome.
platforms: iOS first-class · Android first-class · web best-effort (centered 680px container)
posture: unified-brand
offline: N/A (100% local-first, zero network layer)
```

## Dials

- `DESIGN_EXPRESSION: 4` (Branded-native: custom semantic color/type tokens and fintech content layout; native stack navigation headers and system Switch.)
- `MOTION_INTENSITY: 3` (Native stack/modal transitions + tactile press scale feedback via Reanimated; respects reduced motion; zero jiggling numbers.)
- `VISUAL_DENSITY: 5` (Focused utility: scannable tabular numbers, generous >= 44pt touch targets, hairline dividers instead of card stacks.)

## Signature Element

- **Live Verdict Band** on the Calculator screen: a single high-contrast semantic verdict surface with `tabular-nums` Present Value advantage, break-even Pix threshold bar, and clean Cartao vs. Pix metrics. Everything else on the screen stays quiet (whitespace + hairline rules).

## Nav Read

```text
NAV READ
platforms: iOS + Android (web: best-effort, max-width 680px)
tabs: none (single primary utility screen; 2 secondary destinations do not justify a tab bar)
app/
  _layout.tsx          root GestureHandlerRootView + SafeAreaProvider + native Stack
  index.tsx            Calculadora (live Pix vs. Cartao calculator + verdict + summary)
  projection.tsx       push -> Evolucao Mensal (virtualized FlatList ledger + diverging bars)
  profiles.tsx         modal (pageSheet) -> Perfis de Cartao (create/delete/select presets)
entry points: profiles <- header button (Calculadora) · projection <- "Ver mes a mes" row (Calculadora)
sheets: none
deep links: /, /projection, /profiles
android back: default stack pop everywhere
max taps to any core screen: 1
```

## Design System Commitments

- **Neutral Ramp:** Single warm-neutral slate/zinc family (`light` surface `#F7F7F5` / `#FFFFFF`, `dark` OLED-friendly `#0B0C0E` / `#141619`). Zero mixed warm/cool grays.
- **Single Brand Accent:** Deep Fintech Emerald (`#0D7A5F` light / `#22B58E` dark, saturation < 75%) paired with semantic Amber (`#B45309` / `#E09F3E`) for Pix verdict and muted Slate for Tie. Zero indigo/violet gradients.
- **Typography:** System fonts (SF Pro on iOS, Roboto on Android) with `fontVariant: ['tabular-nums']` on every monetary and percentage value. `includeFontPadding: false` on Android display figures.
- **Icon Family:** `@expo/vector-icons/Feather` exclusively. Zero emoji icons.
- **Radius Scale:** `8` (inputs/pills), `12` (segmented controls/buttons), `16` (verdict hero band).
- **Spacing Grid:** 4/8pt scale (`4, 8, 12, 16, 20, 24, 32`), locked horizontal screen padding `20`.
- **Haptics:** `selectionAsync` on IR toggle, rate-basis switch, and profile selection; `impactAsync(Light)` on reset/save profile. Never on plain navigation taps.
