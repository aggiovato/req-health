# ReqHealth

Synthetic monitoring for your own APIs: define what «working» means for each endpoint (status,
JSON contract, latency), run the checks on demand or on a schedule, and keep every result with the
reason it passed or failed. Rust end to end: an Axum + SQLx backend and a Leptos panel compiled to
WebAssembly.

> Early development. Runs locally; not meant to be exposed to a network yet.

## Requirements

- [rustup](https://rustup.rs) (the toolchain comes from `rust-toolchain.toml`) and a C linker
  (`gcc`; on Fedora `sudo dnf install gcc`)
- Node 24 and pnpm 12 (formatting, commit checks and git hooks only)
- [Task](https://taskfile.dev) 3
- Docker or Podman (local PostgreSQL)

## Getting started

```sh
task setup   # toolchain, cargo tools, Node tooling + git hooks, .env, PostgreSQL, migrations
task dev     # API on http://127.0.0.1:3000 and the panel on http://127.0.0.1:8080
task check   # what CI runs: formatting, clippy, dependency checks, tests, release builds
```

`task` alone lists every task.

## Checking an endpoint from the terminal

```sh
task cli -- https://api.example.com/products --json --field-type /data=array --warn-ms 500
```

It prints one line per rule and exits with 0 (passed, warnings allowed), 1 (failed), 2 (invalid
arguments) or 3 (no usable response: timeout, DNS, connection, TLS, body too large).
`task cli -- --help` lists every rule.

## Layout

```
crates/domain      pure rules: checks, assertions, evaluation, run lifecycle
crates/contracts   REST and SSE types shared by the API and the panel
crates/runner      one HTTP observation within limits (timeout, body cap, no redirects)
apps/api           Axum API and scheduler (PostgreSQL via SQLx)
apps/cli           req-health-check: one check from the terminal
apps/web           Leptos panel (client-side rendering, Trunk)
```
