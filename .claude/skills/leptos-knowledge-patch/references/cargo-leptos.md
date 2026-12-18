# cargo-leptos

## Prebuilt cargo-leptos binaries

Install cargo-leptos 0.2.44 with the shell installer on macOS or Linux, or the
PowerShell installer on Windows.

```sh
curl --proto '=https' --tlsv1.2 -LsSf https://github.com/leptos-rs/cargo-leptos/releases/download/v0.2.44/cargo-leptos-installer.sh | sh
```

```powershell
powershell -ExecutionPolicy Bypass -c "irm https://github.com/leptos-rs/cargo-leptos/releases/download/v0.2.44/cargo-leptos-installer.ps1 | iex"
```

For manual installation, the release provides .tar.gz archives and matching
.sha256 checksums for Apple Silicon and Intel macOS, x64 Windows (MSVC), and
ARM64 and x64 Linux (GNU and musl).

## Development component erasure

The `cargo-leptos` release paired with Leptos 0.8.0 enables
`--cfg=erase_components` for development by default. With Trunk, set the flag
explicitly for development builds.

## Hot reloading on stable Rust

View hot reloading works on the stable toolchain starting in 0.8.4.

## Source locations in release builds

Starting in 0.7.1, opt in to reactive source locations in release builds with
`--cfg locations`.

```sh
RUSTFLAGS="--cfg locations" cargo build --release
```

## Automatic live-reload protocol

The `auto` live-reload protocol option is available again in 0.9.0-beta. It selects
the WebSocket protocol to match the page's HTTP or HTTPS scheme.
