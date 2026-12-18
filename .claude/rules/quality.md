# Quality

| Layer          | Tool                                         | Minimum                                                  |
| -------------- | -------------------------------------------- | -------------------------------------------------------- |
| Domain         | `cargo test` (unit)                          | Every assertion type, severity rule and state transition |
| Services       | `cargo test` with in-memory repository fakes | Each use case's success and error paths                  |
| API + database | `cargo test` + PostgreSQL (`#[sqlx::test]`)  | Each endpoint: status, body, persistence, pagination     |
| Runner         | `cargo test` + a local fixture server        | Slow, invalid JSON, oversized body, timeout, limits      |
| Panel          | `wasm-bindgen-test` where logic lives        | Forms, theme choice, state rendering                     |
| E2E            | Playwright (later)                           | Create a check, run it, read its result; axe a11y        |

- `task check` is the definition of green: `fmt-check`, `lint` (clippy native + wasm32 with zero
  warnings, cargo-deny, cargo-machete), `test`, `build`. CI runs the same tasks.
- Formatting: rustfmt + leptosfmt (Rust), taplo (TOML), Prettier (Markdown, YAML, JSON, CSS,
  HTML). The pre-commit hook formats staged files; commit-msg runs commitlint.
- Not oxlint or ESLint: there is no JavaScript or TypeScript source; clippy is the linter.
- A lint exception is `#[expect(clippy::lint, reason = "…")]` on the smallest item.
- Acceptance matrix A01–A16 of the spec (`docs/`) guides what the MVP tests prove.
