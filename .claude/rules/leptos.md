---
paths:
  - 'apps/web/**'
---

# Leptos (panel)

Leptos **0.8**, client-side rendering (CSR) built by Trunk; SSR and hydration are a later option,
not part of the MVP. Skills: `leptos` and `leptos-knowledge-patch` (current APIs: `signal()`,
`Resource::new`, `LocalResource`, `.into_any()`, `use leptos::prelude::*`). UI work always uses
`impeccable` (and `frontend-design`).

## Layout (`apps/web/src`)

```
main.rs              panic hook + mount
app.rs               router and app shell
pages/<page>.rs      one file per route: reads params, composes components; thin
components/<name>.rs reusable pieces (badges, tables, forms); one component family per file
api/<resource>.rs    HTTP calls returning `contracts` types; the only place that knows URLs
events/              the single SSE subscription per project view, cleanup and REST resync
state/               shared state through context only when 2+ pages need it (theme, project)
```

## Conventions

- Components are `#[component] fn Name(...) -> impl IntoView`; props typed, `#[prop(into)]` for
  strings, `#[prop(optional)]` sparingly. A component that grows past one screen splits.
- Reactive values in views are signals or closures (`{move || ...}`), never a `.get()` evaluated
  once. Branches end with `.into_any()` or use `<Show>`; lists use `<For>` with a stable key.
- Local signals for forms and interaction; persisted definitions and runs belong to the backend,
  the browser holds a refreshable copy.
- Loading, empty, error, queued/running and stale states are designed, not left to chance
  (spec §14.6). `queued`/`running` never look like success.
- Effects only for side effects; derived values are `Memo` or closures.
- SSE: one connection per project view, closed on unmount (`on_cleanup`); on reconnect, refetch
  over REST. SSE updates never reorder a list under the pointer or steal focus.
- Copy is Spanish (`lang="es"`); code and comments are English.

Hard failures: URLs or `fetch` outside `api/` · a `.get()` in a view that should update · an SSE
connection per row · business rules in a component that belong in `domain`.
