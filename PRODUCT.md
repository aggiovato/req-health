# Product

<!-- impeccable:product-schema 1 -->

## Platform

web

## Stack

Confirmed by the owner (spec, Dec 2026): Rust on both sides.

- Panel: Leptos 0.8 as a client-side app (CSR) compiled to WebAssembly, built by Trunk. SSR and
  hydration are an optional later step, not part of the MVP.
- Backend: Axum + Tokio in one process holding the REST API, SSE, the runner and the scheduler;
  PostgreSQL through SQLx; reqwest for the monitored calls.
- A modular monolith, one runner instance. Angular and React were evaluated and discarded for the
  panel; replacing Leptos is not a routine implementation decision.

## Users

- **The owner, as a personal tool** (confirmed): a developer who maintains several APIs of their
  own (yRest and other aggiovato projects) and wants to know, without opening URLs or logs by
  hand, whether each one still behaves as expected. One installation, one workspace.
- Later, not designed in yet: frontend developers checking the data contract they depend on, and
  small teams. Organizations, roles and billing are out of scope.

## Product Purpose

ReqHealth organizes API endpoints, defines what «working» means for each one (status codes, JSON
fields and types, latency thresholds), runs those checks on demand or on a schedule and keeps
every result. It answers: _does my API still do what I expect, checked from where, and since when
has its behaviour changed?_

Success: for any check, the owner sees what was checked, what happened, when it was observed and
which rule failed — and the history still means what it meant when it was recorded.

## Positioning

Synthetic checks with evidence, not a dashboard of green dots. A `200` with a broken contract is a
failure; a `503` can be the expected result of a negative test; a restart leaves a gap, never an
invented result. Every claim the panel makes is tied to a dated, persisted observation.

## Operating Context

- Runs locally, bound to loopback, with PostgreSQL in a container (confirmed). No authentication
  until it is exposed; exposing it requires authentication and a destination policy first.
- Requests leave the backend, not the browser: `localhost` in a check means the runner's machine.
- Typical rituals: after a deploy, run a set of checks to catch visible regressions; leave a
  schedule running and come back to see when something started failing; watch latency drift.
- Interface language: Spanish. Code and repository: English.

## Capabilities and Constraints

- MVP: projects; checks (URL, method, headers, optional body, timeout); assertions on status,
  JSON content (JSON Pointer paths) and latency with `error`/`warning` severity; manual runs
  (`202` + follow-up) and scheduled runs from the backend; history with causes; bounded
  concurrency; SSE updates with REST resync; pause without losing history; light and dark themes.
- A run's lifecycle (`queued`, `running`, `completed`, `interrupted`) is separate from its
  outcome (`passed`, `failed`, `error`). Warnings keep a run passed but visibly degraded.
- Starting limits (configurable): 10 s timeout, 60 s minimum interval, 10 concurrent runs (2 per
  origin), one active run per check, 1 MiB response cap, no retries, no redirects, 30-day
  retention.
- Later, not designed in until confirmed: webhook inbox, environment comparison, request
  sequences, external alerts, CI integration, JSON Schema, import/export, multi-region runners.
- Undecided: final brand name beyond «ReqHealth» (adopted), typography and CSS system, hosting,
  authentication method.

## Brand Commitments

- Name: **ReqHealth** (confirmed by the owner, replacing the spec's provisional «API Monitor»).
- No logo or other brand assets yet.

## Evidence on Hand

- The project specification (local, `docs/`, not versioned).
- No real monitored data, screenshots, users or testimonials. Demo data must be labelled as such
  and never reach the operational views (spec A16).

## Product Principles

1. Evidence over status: every state shown carries when it was observed and why it is what it is.
2. History is never rewritten: edits to a check do not reinterpret past runs.
3. Honest gaps: no observation is invented; «last successful check» instead of «up».
4. Bounded by design: limits, timeouts and concurrency are part of the product, not tuning.
5. Readable code is a feature: the project is also how the owner learns Rust, on both sides.

## Accessibility & Inclusion

WCAG 2.2 AA in light and dark themes. States never rely on colour alone; usable by keyboard, at
320 px and at 200 % zoom; live updates do not steal focus or reorder content under the pointer.
