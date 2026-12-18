//! Root component: app shell and navigation. Pages, components and the API client arrive as their
//! own modules (`pages/`, `components/`, `api/`, `events/`); see `.claude/rules/leptos.md`.

use leptos::prelude::*;

/// The whole panel. Placeholder until the first page is designed.
#[component]
pub fn App() -> impl IntoView {
    view! {
        <main>
            <h1>"ReqHealth"</h1>
        </main>
    }
}
