# External sources

Every external resource copied into the repo, with its exact revision. To update: pick a new
revision, review the diff and update this table.

| Resource                       | Local path                               | Origin and revision                                                                                                                                         | Date       | Licence    | Reason                                                                  |
| ------------------------------ | ---------------------------------------- | ----------------------------------------------------------------------------------------------------------------------------------------------------------- | ---------- | ---------- | ----------------------------------------------------------------------- |
| Skill `leptos`                 | `.claude/skills/leptos/`                 | https://github.com/terminalskills/skills `skills/leptos` @ `7e76370418c652bea0e656b351cdc1644b446fee`                                                       | 2026-12-18 | Apache-2.0 | Leptos 0.8 (CSR, signals, resources, Trunk); current API, not 0.6.      |
| Skill `axum`                   | `.claude/skills/axum/`                   | same repository and commit, `skills/axum`                                                                                                                   | 2026-12-18 | Apache-2.0 | Axum 0.8.9 routing, extractors, errors, middleware, tests (sqlx 0.9).   |
| Skill `leptos-knowledge-patch` | `.claude/skills/leptos-knowledge-patch/` | https://github.com/nevaberry/nevaberry-plugins `plugins/knowledge-patch/patches-claude/leptos-knowledge-patch` @ `51f7f8808ae5974d294b548c92c4794f8c69d129` | 2026-12-18 | MIT        | Leptos 0.8.x changes up to 0.8.23 and the 0.9 beta, release by release. |
| Skill `axum-knowledge-patch`   | `.claude/skills/axum-knowledge-patch/`   | same repository and commit, `…/axum-knowledge-patch`                                                                                                        | 2026-12-18 | MIT        | Axum 0.8 breaking changes, extractors, SSE and streaming details.       |

`api-feature` is this repository's own skill. Rules in `.claude/rules/` are adapted from the
owner's `portfolio`, `super3t` and `q-barbaridad` repositories; the agent `code-simplifier` from
the portfolio's.

Evaluated and not copied: `bobmatnyc/claude-mpm-skills` (Axum; a 171-skill bundle, too broad),
`zhanghandong/rust-skills` (general Rust; overlaps the rules here), Leptos 0.7-only skills
(incompatible API).

## Toolchain (recorded at project creation)

| Tool                                            | Version                  |
| ----------------------------------------------- | ------------------------ |
| Rust (rust-toolchain.toml)                      | 1.100.1, edition 2024    |
| Leptos / Axum / Tokio                           | 0.8.23 / 0.8.9 / 1.54    |
| SQLx (planned) / reqwest (planned) / tower-http | 0.9.1 / 0.13 / 0.7       |
| trunk / leptosfmt / sqlx-cli                    | 0.22.2 / 0.1.34 / 0.9.1  |
| cargo-deny / cargo-machete / taplo-cli          | 0.22.3 / 0.10.1 / 0.10.0 |
| Node / pnpm (tooling only)                      | 24.22.3 / 12.26.0        |
| PostgreSQL (compose.yaml)                       | 18                       |
| Task                                            | 3.54.0                   |
