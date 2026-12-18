---
name: api-feature
description: Adds or extends a feature slice of the ReqHealth API (apps/api/src/features/<feature>/) with one file per layer — routes, handlers, service, repository trait, PostgreSQL repository, models, mappers, errors — plus its migration, contract types and tests. Use when creating an endpoint, a resource or a use case in the API.
---

# API feature slice

Follow `.claude/rules/api-architecture.md`; this skill is the step-by-step. Load the `axum` and
`axum-knowledge-patch` skills for Axum 0.8 details.

## Steps

1. **Contract first.** Add the request/response types to `crates/contracts/src/<resource>.rs`
   (serde, no logic). They are the public API: name fields as the JSON shows them.
2. **Domain.** Rules and invariants that do not need I/O go to `crates/domain` with unit tests.
3. **Migration.** `task db:migration -- <name>`, write `up` and `down`, then `task db:migrate`.
4. **Feature folder** `apps/api/src/features/<feature>/`, creating only the files it needs:
   - `models.rs` — records and newtype ids.
   - `errors.rs` — `#[derive(thiserror::Error)] enum <Feature>Error` + `From<…> for AppError`
     with a stable code per variant.
   - `repository.rs` — `pub trait <Feature>Repository: Send + Sync` with async methods in the
     feature's types.
   - `repository_pg.rs` — `Pg<Feature>Repository { pool: PgPool }` implementing it with
     `query_as!`.
   - `service.rs` — `<Feature>Service` holding `Arc<dyn <Feature>Repository>` (and clock, runner
     handle…); one method per use case.
   - `mappers.rs` — records → contract types.
   - `handlers.rs` — one `async fn` per endpoint: extractors → service → `(StatusCode, Json<_>)`.
   - `routes.rs` — `pub fn routes() -> Router<AppState>` with paths in brace syntax (`/{id}`).
   - `mod.rs` — `mod` declarations and `pub use routes::routes;` (plus types other features need).
5. **Wire it.** Build the service in `state.rs`; nest `features::<feature>::routes()` under
   `/api/v1` in `http/mod.rs`.
6. **Tests.** Service unit tests with an in-memory fake repository; endpoint tests with
   `#[sqlx::test]` through `build_app(state)` and `tower::ServiceExt::oneshot`.
7. **Offline metadata.** `task db:prepare`, then commit `.sqlx/` with the change.
8. `task check` green. CHANGELOG entry under `## [Unreleased]` when user-visible.

## Handler shape

```rust
/// `POST /api/v1/projects/{id}/checks`: creates a check in the project.
pub async fn create(
    State(state): State<AppState>,
    Path(project_id): Path<ProjectId>,
    Json(request): Json<CreateCheckRequest>,
) -> Result<(StatusCode, Json<CheckResponse>), AppError> {
    let check = state.checks.create(project_id, request.try_into()?).await?;
    Ok((StatusCode::CREATED, Json(check.into())))
}
```

The handler extracts, delegates and maps; nothing else.
