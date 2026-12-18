# Views, Components, and Browser APIs

## Typed toggle events

In 0.9.0-beta, `on:toggle` handlers receive a `ToggleEvent`. Update callbacks that
explicitly take a plain `Event`.

## Handle-returning DOM helpers

In 0.9.0-beta, switch calls to handle-returning helpers from the `_with_handle`
names to their unsuffixed names.
[#4388](https://github.com/leptos-rs/leptos/pull/4388)

## Spreading attributes through components

In Leptos 0.7.0, use `attr:` for individual HTML attributes or put `{..}` after
the component props to treat subsequent entries as attributes. Spread
attributes apply to each root element the component renders and can pass
through wrappers such as `Suspense`.

```rust
view! { <A href="/" attr:aria-label="Home" {..} class="nav-link">"Home"</A> }
```

## Attribute interception

Starting in 0.7.1, use `<AttributeInterceptor>` to capture spread attributes and
forward them to a chosen element inside a wrapper component.

## Two-way radio binding

In 0.7.0, use `bind:group` with the same writable `String` signal on each radio
input. The signal holds the selected input's `value`.

```rust
let delivery = RwSignal::new(String::from("email"));
view! {
    <input type="radio" name="delivery" value="email" bind:group=delivery />
    <input type="radio" name="delivery" value="post" bind:group=delivery />
}
```

## Recursive components

In 0.7.0, end a recursive component's returned view with `.into_any()` so the
compiler can determine the size of the view tree.

## Destructuring component props

In 0.7.3, `#[prop(name = "data")]` lets callers pass one `data` prop while the
component destructures the value in its parameter list.

```rust
struct UserInfo {
    email: String,
}

#[component]
fn Account(#[prop(name = "data")] UserInfo { email }: UserInfo) -> impl IntoView {
    view! { <span>{email}</span> }
}
```

## Component prop markers

Starting in 0.8.19, `#[component]` accepts `#[prop(marker)]` on a prop declaration.
[#4774](https://github.com/leptos-rs/leptos/pull/4774)

## Text props as attributes

Starting in 0.7.5, pass a `TextProp` directly as an HTML attribute value, for
example `title=tooltip`.

## Optional props as HTML attributes

Starting in 0.8.16, `MaybeProp` implements `AttributeValue`. Pass a `MaybeProp`
named `tooltip` straight to an element with `view! { <span title=tooltip /> }`.

## Rendering optional values

`<ShowLet>` renders the value inside a reactive `Option` and uses its fallback
for `None` starting in 0.8.8. Starting in 0.8.15, it also accepts a plain `Option`.

## Keyed list rendering and hydration

In 0.8.21 (batch `2026-09-leptos-rs-leptos-release-notes`), non-async HTML rendering
handles `<For>` keys correctly. Hydration processes `<For>` children in the
order they were rendered on the server.
[#4834](https://github.com/leptos-rs/leptos/pull/4834) ·
[#4882](https://github.com/leptos-rs/leptos/pull/4882)
