---
paths:
  - '**/*.rs'
  - '**/Cargo.toml'
---

# Rust

Toolchain pinned in `rust-toolchain.toml` (stable 1.100.1, edition 2024). Lint levels in the
root `Cargo.toml` (`[workspace.lints]`: clippy `all` + `pedantic` as warnings, CI denies warnings).

## Style

- rustfmt (`rustfmt.toml`) for all Rust; leptosfmt first for `view!` markup in `apps/web`.
- Imports: `std`, then external crates, then `crate::`/`super::`. Import traits used only for
  their methods as `use Trait as _`.
- Names say the domain: `CheckRun`, `Outcome::Failed`, `assertion_results`, not `data`, `info`,
  `handle_stuff`. Booleans read as questions (`is_enabled`, `schedule_enabled`).
- Model states with enums, not strings or flag combinations: the run lifecycle and its outcome
  are two enums (spec §10.3), and invalid combinations should not compile.
- Newtypes for identifiers (`ProjectId(Uuid)`, `CheckId`, `RunId`) so they cannot be swapped.
- Constructors validate (`Check::new(...) -> Result<Check, CheckError>`); a value that exists is
  valid. Prefer `TryFrom` for conversions that can fail.

## Errors and panics

- Library code returns `Result` with a `thiserror` enum per module or feature; `anyhow` only in
  `main.rs` and binaries, with `.context(...)` on every `?` that crosses I/O.
- No `unwrap()`/`expect()` outside tests. `expect` is allowed at startup for invariants that make
  the process useless (state why in the message).
- Never `panic!` on input from users, monitored APIs or the database.

## Async and concurrency

- Tokio only. No lock across `.await`; prefer message passing (channels) or `Arc` of immutable
  data. Bound concurrency explicitly (semaphores), never spawn per item without a limit.
- Timeouts on every outbound call; cancellation-safe `select!` branches.

## Tests

- Unit tests beside the code (`#[cfg(test)] mod tests`), integration tests in `apps/api/tests/`.
- Test names state the behaviour: `fails_when_required_field_is_missing`.
- Deterministic fixtures (a local test server), never public APIs or fixed sleeps.

Hard failures: `unsafe` (forbidden) · stringly-typed states · `clone()` sprinkled to silence the
borrow checker without a reason · a blocking call inside async code.
