# Server Functions and Lazy Loading

## Server-function result types

In Leptos 0.8.0, a `#[server]` function can return `Result<T, AppError>` when
`AppError` implements `FromServerFnError`. The macro also accepts aliases such
as `type ApiResult<T> = Result<T, AppError>` in the function signature.

## Actix server functions

In 0.7.1, Actix server functions gained multipart form support and can use Actix
APIs with `!Send` futures.

## WebSocket server functions

In 0.8.0, select `Websocket<InputEncoding, OutputEncoding>` as the protocol and
accept and return `BoxedStream` values. Open the connection from client-side code
and consume the returned stream for incoming messages.

```rust
use leptos::prelude::*;
use server_fn::{codec::JsonEncoding, BoxedStream, ServerFnError, Websocket};

#[server(protocol = Websocket<JsonEncoding, JsonEncoding>)]
async fn echo(
    incoming: BoxedStream<String, ServerFnError>,
) -> Result<BoxedStream<String, ServerFnError>, ServerFnError> {
    Ok(incoming)
}
```

## Server URL overrides for more transports

Starting in 0.8.16, WebSocket server functions honor the configured server URL.
In 0.9.0-beta, the browser and reqwest clients also prepend it for form-data and
streaming requests.

## Default server-function form encoding

The default URL-encoded server-function input in 0.9.0-beta uses `serde_qs` 1.0.
Retest empty collections when upgrading, since they may decode without the
`#[server(default)]` workarounds used with the older codec.

## Bitcode server-function codecs

Server-function inputs and outputs can use `bitcode` serialization starting in
0.8.11. The Serde-compatible Bitcode codec is available starting in 0.8.17.

## Server-function request-body limits

Starting in 0.8.19, the primary non-multipart server-function encodings honor the
web framework's request-body limit. For large requests, adjust Axum's
`DefaultBodyLimit` or Actix's `PayloadConfig`.

## Server-function HTTP error responses

In 0.9.0-beta, server-function middleware errors can set a response content type,
and server-function error responses can use a custom HTTP status code.
[#4249](https://github.com/leptos-rs/leptos/pull/4249) ·
[#4536](https://github.com/leptos-rs/leptos/pull/4536)

## Lazy loading requires a feature

In 0.9.0-beta, enable the `lazy` feature on the `leptos` dependency to continue
using lazy loading and WASM code splitting.

```toml
[dependencies]
leptos = { version = "0.9.0-beta", features = ["lazy"] }
```

## Lazy loading macros

The 0.7.5 release adds `#[lazy]` macros for lazy loading and code splitting.

## Lazy route views

Starting in 0.8.5, implement `LazyRoute` with `#[lazy_route]` to split route code
for WASM. The router starts loading the route's data and view concurrently,
including for nested routes.

```rust
struct AccountRoute(Resource<String>);

#[lazy_route]
impl LazyRoute for AccountRoute {
    fn data() -> Self {
        Self(Resource::new(|| (), |_| async { String::from("Account") }))
    }

    fn view(this: Self) -> AnyView {
        view! {
            <Suspense fallback=|| "Loading…">
                {move || Suspend::new(async move { this.0.await })}
            </Suspense>
        }
        .into_any()
    }
}
```

## Lazy server functions

Starting in 0.8.6, put `#[server]` above `#[lazy]` on a server function to split
its client-side WASM code.

## Preloading lazy functions

Starting in 0.8.19, `lazy_preload!` can start loading a `#[lazy]` function's WASM
code ahead of the call.
