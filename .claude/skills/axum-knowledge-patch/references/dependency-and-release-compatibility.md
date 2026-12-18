# Dependency and release compatibility

## Minimum Rust versions

| Crate | Release | Minimum Rust version |
| --- | --- | --- |
| axum | 0.8.0 | 1.75 |
| axum | 0.8.5 | 1.78 |
| axum | 0.8.9 | 1.80 |
| axum-core | 0.5.0 | 1.75 |
| axum-core | 0.5.3 | 1.78 |

## Yanked dependencies

These releases were yanked after unintended breaking changes:

| Crate | Yanked release | Dependency action |
| --- | --- | --- |
| axum | 0.8.2 | Update lockfiles pinned to it to 0.8.3 or a later 0.8 release. |
| axum-core | 0.5.1 | Select another 0.5 release if a dependency pins 0.5.1. |
| axum-extra | 0.11.0 | Use another release if a dependency pins 0.11.0. |

## Explicit utility features

In axum-extra 0.12.0, enable the Cargo features for the utilities being used:

| Utility | Required feature |
| --- | --- |
| `Cached` | `cached` |
| `OptionalPath` | `optional-path` |
| `WithRejection` | `with-rejection` |
| Handler utilities | `handler` |
| Middleware utilities | `middleware` |
| Routing utilities | `routing` |

```toml
[dependencies]
axum-extra = { version = "0.12", features = ["cached", "with-rejection"] }
```

Remove `async-stream` from the axum-extra dependency's feature list when
upgrading to 0.12; that feature was removed.

Starting in axum-extra 0.12.3, selecting `typed-routing` also enables `routing`,
so typed-routing users can omit a separate `routing` feature entry.

For `OptionalPath` deprecation and unreleased removal, see
[extractors and request bodies](extractors-and-request-bodies.md#deprecated-extractor-removals).

## Protobuf dependency alignment

For axum-extra 0.12.0's Protobuf integration, use `prost = "0.14"` for message
types so they implement the matching `prost::Message` trait.

## TypedPath derive and optional-extractor imports

With axum-macros 0.5.1, a module can use `#[derive(TypedPath)]` while
`OptionalFromRequestParts` is in scope. Upgrade the macros crate if that
trait import causes the derive to fail compilation.
