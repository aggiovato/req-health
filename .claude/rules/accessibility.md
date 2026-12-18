---
paths:
  - 'apps/web/**'
---

# Accessibility

WCAG 2.2 AA (adapted from the portfolio rule).

1. Semantic HTML first: `a` navigates, `button` acts, landmarks, lists for lists, `table` with
   `th scope` for checks and runs.
2. One `h1` per page, logical heading order.
3. Accessible names in Spanish on every icon-only control; decorative SVG `aria-hidden`.
4. Keyboard: everything with Tab, Enter/Space, Escape; no positive `tabindex`; dialogs trap and
   return focus.
5. `:focus-visible` always visible.
6. No information only on hover, in colour alone or behind animation (run states carry text).
7. ARIA only when HTML cannot express it; live updates announced with restraint (`aria-live`
   polite on a summary, never every SSE event).
8. Respect `prefers-reduced-motion`; usable at 200 % zoom and 320 px.

Hard failures: click handlers on non-interactive elements · removed focus outline · icon-only
control without a name · `aria-hidden` on focusable content · status shown by colour alone.
