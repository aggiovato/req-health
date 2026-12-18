# Routing and serving

## Handler and service bounds

In Axum 0.8.0, `Router` and `MethodRouter` require `Sync` for the handlers
and Tower services they store. When migrating a closure handler, check
that its captured values are `Sync`.

## Listener configuration

In Axum 0.8.0, `axum::serve` is generic over the listener and its I/O type.
`Serve::tcp_nodelay` and `WithGracefulShutdown::tcp_nodelay` were removed.
Use `axum::serve::ListenerExt` to configure accepted TCP streams before
serving them.

## CONNECT method routing

In Axum 0.8.0, use `routing::connect(handler)`,
`routing::connect_service(service)`, or the corresponding `MethodRouter`
methods to route CONNECT requests. `MethodFilter::CONNECT` is available
for method filters. Axum 0.8.9 corrects CONNECT endpoint registration in
`MethodRouter`.

For a WebSocket path accepting both HTTP/1.1 GET upgrades and HTTP/2
extended CONNECT, see [WebSockets and streaming](websockets-and-streaming.md#http1-and-http2-upgrades).

## Typed CONNECT routes

Use `RouterExt::typed_connect` to register a CONNECT handler whose route
is derived from its `TypedPath` extractor. The method is available in
axum-extra 0.9.5 and in the 0.10 line.

## Typed path rejection wrappers

Starting in axum-extra 0.9.2, `WithRejection<P, R>` implements `TypedPath`
when `P` is a typed path. This lets a typed route use an extractor such as
`WithRejection<UserPath, ApiError>`.

For feature requirements and the derive/import compatibility fix, see
[dependency and release compatibility](dependency-and-release-compatibility.md).

## Validated path captures

Starting in axum-extra 0.12.6, `vpath!` rejects legacy `:var` and `*var`
captures at compile time. Use brace-style captures such as
`vpath!("/users/{id}")`.

## Trailing-slash redirects by method

**Unreleased — axum-extra.** `RouterExt::route_with_tsr` redirects only
requests whose method the supplied `MethodRouter` handles. Separate GET
and POST registrations on the same path can coexist because their
redirects are registered by method.

```rust
use axum::{routing::{get, post}, Router};
use axum_extra::routing::RouterExt;

fn app() -> Router {
    Router::new()
        .route_with_tsr("/items", get(|| async { "read" }))
        .route_with_tsr("/items", post(|| async { "write" }))
}
```

## Typed query routing

**Unreleased — axum-extra.** The typed routing API adds
`axum_extra::routing::RouterExt::typed_query`.
