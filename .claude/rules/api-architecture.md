---
paths:
  - 'apps/api/**'
  - 'crates/**'
---

# API architecture

Readability wins over terseness: a feature is a folder and each layer is its own file, even when
a file is short. Someone opening `checks/` should find the HTTP surface, the use cases and the SQL
without reading the others.

## Crates and dependency direction

| Crate              | May depend on                                            |
| ------------------ | -------------------------------------------------------- |
| `crates/domain`    | `std` and small pure crates (`serde_json`, `url`, ids)   |
| `crates/contracts` | `domain`, `serde`; compiles for wasm32                   |
| `crates/runner`    | `domain`, reqwest, Tokio; observes, never judges         |
| `apps/api`         | `domain`, `contracts`, `runner`, Axum, Tokio, SQLx       |
| `apps/cli`         | `domain`, `runner`, clap, Tokio                          |
| `apps/web`         | `contracts` (and `domain` only for pure helpers), Leptos |

`domain` never sees HTTP, SQL, clocks or async. The evaluator (an observed response + the check's
assertions → assertion results and outcome) lives there, so it is tested without a network and
reused by the CLI and the API alike.

## Inside the API (`apps/api/src`)

```
main.rs                   startup: telemetry, config, pool, runner, scheduler, serve, shutdown
lib.rs                    module tree; `build_app(state)` for integration tests
config.rs                 validated configuration (env → typed values, errors at startup)
state.rs                  AppState: the composition root, the one place that picks implementations
error.rs                  AppError, its stable codes and the status table (`IntoResponse`)
telemetry.rs              tracing subscriber
http/                     router composition, shared layers, health/readiness
features/<feature>/
  mod.rs                  the feature's public surface: `pub fn routes() -> Router<AppState>` and
                          the types other features may use; nothing else is `pub`
  routes.rs               paths and methods → handlers (no logic)
  handlers.rs             HTTP only: extract, call the service, map to status + contract type
  service.rs              use cases: validation, rules, orchestration; never sees Axum types
  repository.rs           the repository trait, in the feature's own types
  repository_pg.rs        its PostgreSQL implementation (SQLx); reads and writes, no rules
  models.rs               records and value types of the feature
  mappers.rs              records ↔ contract types (when there is more than a field copy)
  errors.rs               the feature's error enum (`thiserror`), converted into `AppError`
execution/                capacity around `req-health-runner`: how many HTTP operations run at
                          once (the request itself — timeout, body cap, measurement — is that
                          crate, which observes and never judges)
scheduler/                due checks → queued runs; recovery after restart
events/                   SSE fan-out (broadcast), event types from `contracts`
```

Features: `projects`, `checks`, `runs`. Cross-feature use goes through the other feature's
`mod.rs` exports only, in one direction (`runs` → `checks` → `projects`), never in a cycle.

A feature with several use cases splits `service.rs` by use case (`service/create.rs`,
`service/execute.rs`) before it passes ~200 lines. Create a folder or file only with its first
real content; do not scaffold empty layers.

## Layer contracts

- **Handlers** take extractors, call one service method, return `Result<impl IntoResponse,
AppError>`. No SQL, no business rule, no `reqwest`.
- **Services** receive their dependencies (repositories, clock, runner handle) as fields set in
  `state.rs`. They return the feature's error type; they never build HTTP responses.
- **Repositories** are traits when a service needs a second implementation (an in-memory fake for
  its unit tests) — that is the default for features with rules. Services are generic over them
  (`RunService<R, C, P>`), not `Arc<dyn …>`: async trait methods are not object-safe and a generic
  needs no extra crate. A pure lookup used once may call SQLx from the service's module without a
  trait; say why in a comment.
- **Errors**: `thiserror` in library code, `anyhow` only in `main.rs` and binaries. Every
  `AppError` has a stable `code` (`CHECK_DISABLED`) and maps to one status. A failed check of a
  monitored API is data in a `CheckRun`, never a 5xx of ReqHealth.

## SQL and SQLx

- Migrations in `apps/api/migrations/` (`task db:migration -- <name>`), reversible, never edited
  once merged. Timestamps are `timestamptz`, stored in UTC, read as `time::OffsetDateTime`
  (chrono is unmaintained).
- Prefer the checked macros (`query_as!`); run `task db:prepare` and commit `.sqlx/` with the
  change (CI builds with `SQLX_OFFLINE=true`). Dynamic SQL goes through `QueryBuilder`, never string
  concatenation.
- Assertions and their results may be validated JSONB at first (spec §10.1).
- A scheduled run and the move of its `next_run_at` happen in one transaction.

## Runner and async

- One `reqwest::Client` and one `PgPool`, shared through `AppState` (cheap clones).
- Concurrency is explicit: a global `Semaphore`, a per-origin limit and at most one active run per
  check. `async` never means unbounded `tokio::spawn`.
- No lock held across `.await`. Blocking or CPU-heavy work goes to `spawn_blocking`.
- Commit the result before publishing its SSE event; the event is a hint, REST is the truth.
- Redact `Authorization`, cookies and token-looking query values in logs and stored diagnostics.

## Hard failures

SQL or `reqwest` in a handler · an Axum type in a service or the domain · `unwrap()`/`expect()`
outside tests and startup · a run outcome invented after a restart (it is `interrupted`) · a
secret in a response, log or stored snapshot · a feature importing another feature's internals.
