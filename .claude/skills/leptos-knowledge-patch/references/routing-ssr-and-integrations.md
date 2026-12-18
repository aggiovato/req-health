# Routing, SSR, and Integrations

## Reactive protected routes

In Leptos 0.7.0, `<ProtectedRoute>` reevaluates its condition as reactive state
changes and uses `Suspense` to support resource-backed conditions.

## Router view transitions

In 0.7.0, set `transition=true` on `<Routes>` or `<FlatRoutes>` to use the browser
View Transition API during navigation. On `<html>`, target `.routing-progress`
while navigating, `.router-back` for back navigation, and `.router-outlet-0`,
`.router-outlet-1`, and so on for the depth of the changing outlet.

## Repeated query parameters

In 0.7.0, `ParamsMap` can preserve both values in a query such as
`?tag=rust&tag=wasm`. Its API distinguishes adding a value from replacing the
values for a key, and reading one value from reading all values.

## Raw identifiers in parameter structs

Starting in 0.7.5, `#[derive(Params)]` supports raw identifiers such as `r#type`
for parameters whose names are Rust keywords.

## Stable parameter derives

Starting in 0.8.16, `#[derive(Params)]` works without a nightly toolchain.

## Iterating borrowed parameter maps

Starting in 0.8.16, iterate over a borrowed `ParamsMap` with
`for entry in &params` to retain the map for later use.

## Typed parameters to parameter maps

In 0.9.0-beta, the router supports conversion from `Params` to `ParamsMap`, so
code that starts with typed route parameters can obtain a parameter map.
[#4553](https://github.com/leptos-rs/leptos/pull/4553)

## Client-side routing for islands

In 0.8.0, enable `islands-router` to get client-side navigation in an islands app
while hydrating its interactive islands.

## Route fallback responses

In 0.8.0, server-rendered router fallbacks can set a custom HTTP status or
redirect. In an Axum fallback, set the status through
`leptos_axum::ResponseOptions`.

## Axum router state after registration

The 0.9.0-beta Axum integration can leave a non-unit state type on the router, so
it can be composed with other routes before supplying the remaining state.

## Permanent router redirects

The 0.9.0-beta router supports permanent redirects that emit HTTP 301 on the
server. [#4775](https://github.com/leptos-rs/leptos/pull/4775)

## Request origin during SSR

In 0.9.0-beta, the server-side router's `Url::origin()` returns the request's
actual origin. Use it when building absolute URLs during SSR.

## Removed async rendering helper

`render_app_async_stream_with_context` was removed in 0.9.0-beta. Update
integrations that call it directly.
[#4309](https://github.com/leptos-rs/leptos/pull/4309)

## Submit input values in forms

In 0.8.21 (batch `2026-09-leptos-rs-leptos-release-notes`), when a named submit
input submits a Leptos `<Form>`, its name and value are included in the submitted
`FormData`. This lets the receiver distinguish actions chosen through different
submit inputs. [#4836](https://github.com/leptos-rs/leptos/pull/4836)

## Externally supplied CSP nonces

Starting in 0.8.19 and 0.9.0-beta, use `Nonce::from_value` to bring an existing
CSP nonce into Leptos. Use the same nonce in the CSP header and rendered markup.

## CSP nonce lookup without the nonce feature

In Leptos 0.8.21, `use_nonce()` is available even when the `nonce` Cargo feature
is disabled. [#4828](https://github.com/leptos-rs/leptos/pull/4828)

## CSP nonce on WebAssembly preloads

In 0.8.21, the generated WebAssembly preload uses the active CSP nonce.
[#4844](https://github.com/leptos-rs/leptos/pull/4844)

## Deferred hydration scripts

Starting in Leptos 0.8.23 (batch `2026-10-leptos-rs-leptos-release-notes`), pass
`defer=true` to `<HydrationScripts>` in the server-rendered document shell to
request deferred script execution.
[#4889](https://github.com/leptos-rs/leptos/pull/4889)

```rust
view! { <HydrationScripts options defer=true /> }
```
