# Reactivity, Resources, and Stores

## Automatic batching

In Leptos 0.7.0, remove `batch` calls and run their bodies directly. Reactive
updates now batch automatically.

## Synchronous effect batching

Starting in 0.8.11, use
`effect::immediate::batch(|| { /* signal writes */ })` to defer immediate effects
until the batch finishes.

## Signal calls on stable Rust

In 0.9.0-beta, signals dereference to callable values on stable and nightly Rust.
Change props that accept both signals and closures from `impl Fn() -> T` to
`impl SignalOrFn<Output = T>` because signals no longer implement the `Fn` traits
directly on nightly.

```rust
use leptos::prelude::*;

let (count, set_count) = signal(42);
set_count(13);
assert_eq!(count(), 13);
```

## Local resource and action values

In 0.8.0, `LocalResource` exposes its values directly, so remove dereferences that
existed solely to unwrap `SendWrapper`. Update action code that explicitly uses
the former `SendOption` wrapper to work with an ordinary `Option`.

## Borrowed selector keys

In 0.8.0, pass keys to `Selector::selected` by reference, as in
`selector.selected(&key)`.

## Resource writes

Starting in 0.8.3, use `Resource::write()` to mutate a resource's stored value
directly.

## Resource fetcher dependencies

Starting in 0.8.3, put reactive reads that should trigger a refetch in the source
closure passed to `Resource::new`. Reads inside the fetcher's `async` block are
untracked.

## Closure conversions

Starting in 0.8.14, closure-to-wrapper `From` conversions are available again for
types including `Signal`, `ArcSignal`, and `Callback`. For example,
`let label: Signal<&str> = (|| "Ready").into();`.

## Deserializing signals

Starting in 0.8.16, deserialize directly into `Signal<T>` when `T` implements
Serde's `Deserialize`.

## Keyed store patch notifications

Starting in 0.8.19, a patch that changes the structure of a keyed collection
notifies subscribers of the structural change.

## Store subfields as optional props

Starting in 0.8.21 (batch `2026-09-leptos-rs-leptos-release-notes`), convert a
reactive store subfield directly into a `MaybeProp`. For example,
`let tooltip: MaybeProp<String> = store.tooltip().into();` converts a tooltip
subfield for use as a component prop.
[#4867](https://github.com/leptos-rs/leptos/pull/4867)

## Error boundaries with local resources

In 0.8.21, errors from inside a `<Suspense>` that tracks only `LocalResource`
values reach the enclosing `<ErrorBoundary>`.
[#4827](https://github.com/leptos-rs/leptos/pull/4827)

## Resource reads in reactive attributes

In 0.8.21, resource-read checks also apply when an HTML attribute gets its value
from a `Signal` or `Memo` that reads a resource.
[#4859](https://github.com/leptos-rs/leptos/pull/4859)
