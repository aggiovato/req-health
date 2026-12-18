# Migration and Configuration

## Custom render and attribute conversions

In Leptos 0.7.0, implement `IntoRender` for custom values used as view children
and `IntoAttributeValue` for custom HTML attribute values. Migrate existing
`IntoView` and `IntoAttribute` implementations for those uses to the corresponding
new traits.

## Configuration string fields

In 0.7.0, the former `String` fields in `LeptosOptions` now use `Arc<str>`.
Pass `field.as_ref()` to APIs that need a `&str`.

## Configuration construction

In 0.8.0, replace `LeptosOptions::default()` and `ConfFile::default()` with
explicit construction or load the options with
`get_configuration(None)?.leptos_options`.

## Axum 0.8 integration

For Leptos 0.8.0, upgrade your Axum dependency to 0.8 alongside `leptos_axum` so
their Axum types match. Use Axum's brace syntax for paths registered directly on
its router, such as `/posts/{id}` and `/files/{*rest}`.

## Independent crate patch versions

Starting in 0.8.6, Leptos workspace crates receive patch releases independently.
Choose the published version of each crate when pinning dependencies.

## Hashed stylesheets

In 0.7.0, switch from `<Stylesheet>` to `<HashedStylesheet>` when using
`cargo-leptos` stylesheet hashing so the link points to the hashed file.

## Stylesheet file paths

Starting in 0.8.18, use `LeptosOptions::css_file_path()` to resolve the generated
stylesheet's path on disk.
