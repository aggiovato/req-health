# Changelog

Notable changes to ReqHealth, newest first. The format follows
[Keep a Changelog](https://keepachangelog.com/en/1.1.0/) and versions follow
[Semantic Versioning](https://semver.org/). `task release:*` turns the Unreleased heading into the
new version and date.

## [Unreleased]

### Added

- REST API `/api/v1` on PostgreSQL: projects, checks and runs. A run is requested with `202`,
  executed in the background (at most 10 at once, one per check) and stored with its result; each
  run keeps the definition it executed, so editing a check never rewrites history. Runs left in
  flight by a stopped process become `interrupted` on the next start; queued ones are resumed.
  `/health/ready` checks the database. Two edits of the same check at once never lose one: the
  later gets `409 CHECK_CHANGED`.

- `req-health-check`: check an endpoint from the terminal. Rules on the status code, a valid JSON
  body, JSON fields (exists, type, exact value) and latency, required or as a warning; a report
  per rule in Spanish and exit codes for scripts. Timeouts, DNS, connection, TLS and oversized
  bodies are told apart and never reported as a status code. Numbers compare by value (`1`
  equals `1.0`); a URL with a user or password is refused, so credentials are never stored.

- Project foundations: Cargo workspace (domain, contracts, API, Leptos panel), formatting and lint
  rules, git hooks, Taskfile, local PostgreSQL and CI.
