---
paths:
  - 'apps/web/style/**'
  - 'apps/web/src/**'
---

# Design tokens

The visual system is decided with impeccable (`new-work`) when the panel is built, and recorded
in `DESIGN.md` from the built UI. The spec's «grafito y cobre» palette (dark and light) is the
brief to start from, not a finished system.

- Three layers: primitives (`--ref-*`, raw values) → semantic roles (`--color-surface`,
  `--color-text-secondary`, `--color-primary`, `--color-success|warning|error`, light and dark)
  → component classes. Components use roles only.
- Never a hex, `rgb()`/`oklch()` or `--ref-*` outside `apps/web/style/tokens/`.
- Copper is action and selection, never a status. Green, amber and red are reserved for run
  outcomes and always come with a text label and an icon or symbol.
- Theme: `Automático` (follows `prefers-color-scheme`), `Oscuro`, `Claro`; an explicit choice is
  stored locally and resolved before first paint.
- Name new tokens by role, not hue.

## Accessibility contract

Body and secondary text ≥ 4.5:1 on surface and background in both themes; text on primary ≥ 4.5:1;
focus ring ≥ 3:1 and distinct from status colours. Re-check when a value changes.
