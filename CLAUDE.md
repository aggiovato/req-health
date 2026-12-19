# ReqHealth

Synthetic monitoring of APIs: the owner registers endpoints, defines what «working» means for each
one (status, JSON contract, latency), runs the checks manually or on a schedule and keeps every
result with its cause. Rust end to end: an Axum + SQLx backend (API, SSE, runner, scheduler in one
process) and a Leptos 0.8 panel compiled to WebAssembly. A personal tool first, run locally.

- Product truth: `PRODUCT.md` (impeccable). Visual system: `DESIGN.md`, written by impeccable from
  the built panel (does not exist yet). Read both before UI work.
- Full specification: `docs/api-monitor-rust-leptos-especificacion.md` (Spanish; «API Monitor» was
  the provisional name). Its numbered sections (§) and acceptance matrix (A01–A16) are referenced
  from the rules.
- Language: everything versioned is English (code, comments, `.claude/`, commits). User-facing copy
  is Spanish, `lang="es"`.

## Environment

- Rust 1.100.1 stable, edition 2024 (`rust-toolchain.toml`, with `wasm32-unknown-unknown`).
  Node `24.22.3` (`.nvmrc`) and pnpm 12 for tooling only. Task v3. Docker or Podman.
- `task setup` installs the toolchain, the pinned cargo tools, the Node tooling and git hooks,
  creates `.env` from `.env.example` and starts and migrates the local PostgreSQL. `task` alone
  lists every task.
- `docs/` is **local only** (gitignored): spec and notes. Never commit it or copy long passages into
  versioned files; it may be missing in another clone.

## Commands

| Task                               | What it does                                                           |
| ---------------------------------- | ---------------------------------------------------------------------- |
| `task setup`                       | Toolchain, cargo tools, pnpm install (+ hooks), `.env`, PostgreSQL     |
| `task dev`                         | API (:3000) and panel (:8080, proxies `/api`) together, lines prefixed |
| `task dev:api` / `dev:web`         | One of them alone                                                      |
| `task db:up` / `db:down`           | Local PostgreSQL 18 (compose.yaml, port 55432)                         |
| `task db:migration -- <name>`      | New reversible SQLx migration in `apps/api/migrations/`                |
| `task db:migrate` / `db:reset`     | Apply migrations / drop the volume and start fresh                     |
| `task db:prepare`                  | Refresh `.sqlx/` offline metadata (commit it with the query change)    |
| `task fmt` / `fmt-check`           | leptosfmt + rustfmt + taplo + Prettier                                 |
| `task clippy`                      | Clippy native and wasm32, workspace lints, zero warnings               |
| `task deps`                        | cargo-deny (advisories, licences, bans, sources) + cargo-machete       |
| `task lint`                        | `clippy` + `deps`                                                      |
| `task cli -- <url> [rules]`        | Run `req-health-check` (`task cli -- --help` lists the rules)          |
| `task test`                        | Tests of the native crates (the API's need `task db:up`)               |
| `task build` / `build:web`         | Release API binary + Trunk build of the panel (`build:web` alone)      |
| `task shots`                       | Impeccable screenshots of the running panel (desktop, tablet, phone)   |
| `task check`                       | `fmt-check`, `lint`, `test`, `build`, in CI order                      |
| `task release:patch\|minor\|major` | Release PR (see Git)                                                   |

A change is not done until `task check` is green.

CI (`.github/workflows/ci.yml`): `workspace` (Prettier, taplo, commitlint on PRs), `rust` (fmt,
clippy, tests, cargo-deny, machete), `web` (Trunk release build, bundle sizes in the summary) and
the **CI** gate, the single required check. On `main`, a merged release PR is tagged and published
and the portfolio is told. Nothing deploys: ReqHealth runs locally. Actions are pinned by SHA
(Dependabot moves them, 7-day cooldown; cargo, npm and actions grouped). SQLx compiles offline in
CI (`SQLX_OFFLINE=true` against `.sqlx/`).

## Git

- Remote (to create) `git@github-aggiovato:aggiovato/req-health.git` (SSH alias for the
  **aggiovato** key); local identity `Aggiovato <144490504+aggiovato@users.noreply.github.com>`,
  already set in this repo. Never use the global (work) identity.
- **One branch per phase or feature, from `main`** (`phase/<n>-<slug>`, `feat/<slug>`), merged
  through a PR so CI validates it. Never commit directly to `main`.
- Conventional Commits, **header only**: `type(scope): summary`, lowercase, imperative, no body,
  **no `Co-Authored-By` or any trailer**, at most 100 characters. Types: `feat`, `fix`,
  `refactor`, `test`, `docs`, `chore`, `ci`, `build`, `perf`. Scopes: `api`, `web`, `domain`,
  `contracts`, `db`, `runner`, `cli`, `scheduler`, `events`, `ui`, `tooling`, `deps`, `release`.
  Example: `feat(runner): cap response bodies at 1 mib`. Enforced by the `commit-msg` hook
  (commitlint); `pre-commit` formats staged files (lint-staged: leptosfmt, rustfmt, taplo,
  Prettier).
- PR descriptions record the commands run, real versions and measurements (widths and themes for
  UI). No attribution trailers in PRs either.
- **Releases**: one SemVer for the workspace (`[workspace.package] version` in `Cargo.toml`,
  mirrored in `package.json`) and `CHANGELOG.md` (notable changes under `## [Unreleased]` as they
  land). `task release:minor` (or patch/major), from an up-to-date `main`, opens
  `release/vX.Y.Z` with `chore(release): vX.Y.Z`. Merging its PR is the release: CI tags `vX.Y.Z`,
  publishes the GitHub release with those notes and tells the portfolio (`portfolio.yml`, secret
  `PORTFOLIO_TOKEN`; without it that step is skipped with a notice). Never push a tag by hand.
- **Commit or push only when asked.**

## Architecture (fixed)

```
crates/
  domain/      req-health-domain: pure rules (checks, assertions, evaluation, run lifecycle)
  contracts/   req-health-contracts: REST /api/v1 and SSE types (serde, native + wasm32)
  runner/      req-health-runner: one HTTP observation within limits (reqwest), no verdicts
apps/
  api/         req-health-api: Axum API, SSE, scheduler; PostgreSQL via SQLx
  cli/         req-health-cli: `req-health-check`, one check from the terminal
  web/         req-health-web: Leptos 0.8 CSR panel, built by Trunk (wasm32)
```

| Crate       | May depend on                                        |
| ----------- | ---------------------------------------------------- |
| `domain`    | nothing with I/O, async, HTTP, SQL or UI             |
| `contracts` | `domain`, `serde`                                    |
| `runner`    | `domain`, reqwest, Tokio                             |
| `api`       | `domain`, `contracts`, `runner`, Axum, Tokio, SQLx   |
| `cli`       | `domain`, `runner`, clap, Tokio                      |
| `web`       | `contracts` (`domain` for pure helpers only), Leptos |

Inside the API each feature (`projects`, `checks`, `runs`) is a folder with **one file per
layer** — `routes`, `handlers`, `service`, `repository` (trait), `repository_pg`, `models`,
`mappers`, `errors` — composed in `state.rs` and mounted in `http/`. Readability over terseness:
split by responsibility before a file mixes layers. Details: `.claude/rules/api-architecture.md`;
the `api-feature` skill walks through adding one.

### Non-negotiables (from the spec)

- A run's lifecycle (`queued → running → completed | interrupted`) and its outcome
  (`passed | failed | error`) are separate; no outcome before completion.
- Never invent an observation: a restart marks in-flight runs `interrupted`; downtime is a gap.
- Editing a check never reinterprets past runs (each run keeps its revision or a sanitized
  snapshot, without credentials).
- A failure of a monitored API is data in a run, never a 5xx of ReqHealth.
- Commit results before publishing their SSE event; REST is the truth, SSE a hint.
- Explicit limits on concurrency, time, body size and queue; no automatic retries in the MVP.
- Secrets never appear in responses, logs or stored snapshots. Timestamps stored in UTC.

## Delivery plan (spec §17)

1. Terminal checker (reqwest + domain rules) · 2. API + PostgreSQL · 3. Leptos panel (milestone:
   three endpoints registered, run and read from the panel) · 4. Scheduler, limits, SSE, recovery.

## Rules (`.claude/rules/`)

| Rule                | Scope                 | Purpose                                             |
| ------------------- | --------------------- | --------------------------------------------------- |
| `coding-guidelines` | always                | Readability first, simplicity, surgical changes     |
| `rust`              | `**/*.rs`, manifests  | Style, enums and newtypes, errors, async, tests     |
| `api-architecture`  | `apps/api`, `crates`  | Crates, feature layers, SQLx, runner, hard failures |
| `leptos`            | `apps/web`            | Leptos 0.8 CSR layout and conventions               |
| `design-tokens`     | `apps/web` styles/src | Token layers, status colours, themes, contrast      |
| `accessibility`     | `apps/web`            | WCAG 2.2 AA                                         |
| `quality`           | everything            | Tests per layer, tooling, definition of green       |

## Skills and agents

`leptos`, `axum` (terminalskills) and `leptos-knowledge-patch`, `axum-knowledge-patch`
(nevaberry), pinned; origins in `.claude/sources.md`. `api-feature` is this repo's own. UI work
also uses `impeccable` (always) and `frontend-design`. Agent: `code-simplifier`.

## Definition of done

`task check` green. For UI: works at 320–430, 768–1024 and ≥ 1280 px in light and dark; keyboard
and screen-reader names checked; impeccable's detector clean and the change looked at in
screenshots (`task shots`).
