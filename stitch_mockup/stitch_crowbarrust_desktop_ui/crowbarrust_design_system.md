---
name: "CrowbarRust Modern Flat"
description: "Clean, flat modern desktop design system on an 8px grid with 6px radii, 1px borders, Inter + JetBrains Mono typography, #E8772E orange accent, and dark/light themes."
---

## Overview

CrowbarRust is a modern desktop modding utility for Source and GoldSource game models. The interface pairs a slim left navigation sidebar with flat, calm cards, thin 1px borders, generous 8px-grid spacing, and a collapsible bottom output log. Dark mode is the default theme (`#16181D` background, `#1F2229` surface, `#E6E8EB` text), paired with a full light mode (`#F6F7F9` background, `#FFFFFF` surface, `#1C1E21` text).

## Colors

A single orange accent (`#E8772E`) anchors the primary filled action button, active sidebar indicator, and focus rings. Dark mode uses deep slate neutrals (`#16181D` / `#1F2229`); light mode uses crisp cool grays (`#F6F7F9` / `#FFFFFF`). Dark text (`#111317`) on `#E8772E` ensures >6:1 WCAG AA contrast on primary buttons.

```yaml
colors:
  light:
    primary: "#E8772E"
    on-primary: "#111317"
    primary-container: "#FDECE1"
    on-primary-container: "#8A3B08"
    secondary: "#475569"
    on-secondary: "#FFFFFF"
    secondary-container: "#E2E8F0"
    on-secondary-container: "#1E293B"
    tertiary: "#0F766E"
    on-tertiary: "#FFFFFF"
    tertiary-container: "#CCFBF1"
    on-tertiary-container: "#134E4A"
    error: "#DC2626"
    on-error: "#FFFFFF"
    error-container: "#FEE2E2"
    on-error-container: "#991B1B"
    background: "#F6F7F9"
    on-background: "#1C1E21"
    surface: "#FFFFFF"
    surface-dim: "#ECEEF2"
    surface-bright: "#FFFFFF"
    surface-container-lowest: "#FFFFFF"
    surface-container-low: "#F6F7F9"
    surface-container: "#ECEEF2"
    surface-container-high: "#E4E7EC"
    surface-container-highest: "#DCE0E6"
    on-surface: "#1C1E21"
    surface-variant: "#E4E7EC"
    on-surface-variant: "#555C68"
    outline: "#8F95A0"
    outline-variant: "#D9DCE2"
    inverse-surface: "#1F2229"
    inverse-on-surface: "#E6E8EB"
    inverse-primary: "#E8772E"
    shadow: "#000000"
    scrim: "#000000"
  dark:
    primary: "#E8772E"
    on-primary: "#111317"
    primary-container: "#3B2214"
    on-primary-container: "#FDBA8C"
    secondary: "#94A3B8"
    on-secondary: "#0F172A"
    secondary-container: "#272B34"
    on-secondary-container: "#E6E8EB"
    tertiary: "#2DD4BF"
    on-tertiary: "#042F2E"
    tertiary-container: "#134E4A"
    on-tertiary-container: "#CCFBF1"
    error: "#F87171"
    on-error: "#450A0A"
    error-container: "#7F1D1D"
    on-error-container: "#FECACA"
    background: "#16181D"
    on-background: "#E6E8EB"
    surface: "#1F2229"
    surface-dim: "#121418"
    surface-bright: "#272B34"
    surface-container-lowest: "#121418"
    surface-container-low: "#191C22"
    surface-container: "#1F2229"
    surface-container-high: "#272B34"
    surface-container-highest: "#303540"
    on-surface: "#E6E8EB"
    surface-variant: "#272B34"
    on-surface-variant: "#9CA3AF"
    outline: "#666C7A"
    outline-variant: "#2E333F"
    inverse-surface: "#F6F7F9"
    inverse-on-surface: "#1C1E21"
    inverse-primary: "#E8772E"
    shadow: "#000000"
    scrim: "#000000"
```

## Typography

**Inter** handles all interface copy (`13px` body, `18px` screen titles), and **JetBrains Mono** handles file paths, compiler flags, and the collapsible output log.

```yaml
typography:
  headline-sm:
    fontFamily: "Inter"
    fontSize: 18px
    fontWeight: 600
    lineHeight: 24px
    letterSpacing: -0.2px
  title-md:
    fontFamily: "Inter"
    fontSize: 15px
    fontWeight: 600
    lineHeight: 20px
    letterSpacing: -0.1px
  title-sm:
    fontFamily: "Inter"
    fontSize: 13px
    fontWeight: 600
    lineHeight: 18px
    letterSpacing: 0px
  body-md:
    fontFamily: "Inter"
    fontSize: 13px
    fontWeight: 400
    lineHeight: 18px
    letterSpacing: 0px
  body-sm:
    fontFamily: "Inter"
    fontSize: 12px
    fontWeight: 400
    lineHeight: 16px
    letterSpacing: 0px
  label-md:
    fontFamily: "Inter"
    fontSize: 13px
    fontWeight: 500
    lineHeight: 18px
    letterSpacing: 0px
  label-sm:
    fontFamily: "Inter"
    fontSize: 12px
    fontWeight: 500
    lineHeight: 16px
    letterSpacing: 0px
  mono-md:
    fontFamily: "JetBrains Mono"
    fontSize: 12px
    fontWeight: 400
    lineHeight: 18px
    letterSpacing: 0px
  mono-sm:
    fontFamily: "JetBrains Mono"
    fontSize: 12px
    fontWeight: 400
    lineHeight: 16px
    letterSpacing: 0px
```

## Layout & Spacing

The desktop window defaults to `1100x720` and remains usable down to `800x600`. A slim left sidebar (`Library`, `Model`, `Release`, `App`) sits beside a scrollable main workspace containing the screen title, input/output path card, option cards with collapsible `Advanced options`, a sticky action bar, and a collapsible bottom log panel. All spacing follows an 8px grid (with a 4px half-step for micro-alignment).

```yaml
spacing:
  gutter-xs: 4px
  gutter-sm: 8px
  gutter-md: 16px
  gutter-lg: 24px
  gutter-xl: 32px
  section: 24px
  page-margin: 16px
```

## Elevation & Depth

Flat surface layering with zero heavy shadows, gradients, or glassmorphism. Cards, inputs, sidebar, and log panels are separated by subtle surface stepping (`background` -> `surface`) and crisp 1px `outline-variant` borders.

## Shapes

Consistent `6px` corner radius (`rounded-md` / `rounded`) across cards, buttons, inputs, and sidebar active items, with `4px` (`rounded-sm`) for checkboxes and nested badges.

```yaml
rounded:
  none: 0px
  sm: 4px
  DEFAULT: 6px
  md: 6px
  lg: 8px
  xl: 12px
  full: 9999px
```

## Motion & Micro-interaction

Calm, immediate 120ms transitions on hover, focus, and collapsible panel toggles. No decorative motion.

```yaml
motion:
  state-change:
    duration: 120ms
    delay: 0ms
    timingFunction: ease-out
```

## Voice & Content Strategy

Every control, label, group, and Source/GoldSource modding workflow is preserved verbatim (`MDL`, `QC`, `QCI`, `SMD`, `VTA`, `VRD`, `$texturegroup`, `$definebone`, `$DeclareSequence`). Rarely used options live inside a collapsible `Advanced options` section so primary workflows stay scannable.

## Components

Component implementations live as individual HTML sticker sheet files in `components/`.

- **Button** → `@components/button.html` — `button-primary`, `button-secondary`
- **Checkbox** → `@components/checkbox.html` — `checkbox-standard`, `checkbox-group`
- **Input Field** → `@components/input-field.html` — `input-field-text`
- **Select** → `@components/select.html` — `select-native`
- **Tabs** → `@components/tabs.html` — `tabs-horizontal`
- **Typography** → `@components/typography.html` — `typography-title`, `typography-body`, `typography-label`, `typography-mono`
