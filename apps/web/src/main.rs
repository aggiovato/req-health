//! ReqHealth panel entry point: installs the panic hook and mounts the app on `<body>`.

mod app;

fn main() {
    // Rust panics show up in the browser console instead of as an opaque wasm trap.
    console_error_panic_hook::set_once();
    leptos::mount::mount_to_body(app::App);
}
