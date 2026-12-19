# Coding guidelines

Adapted from the owner's portfolio, super3t and q-barbaridad rules. Always apply.

1. **Think first.** State assumptions; if a request has two readings, present them and recommend
   one. Product decisions come from `PRODUCT.md` and the local spec (`docs/`, when present); say
   so when a request contradicts them.
2. **Readable over short.** Prefer one responsibility per file and per function, named for what it
   does, over packing related code together. Layers are separate files (see `api-architecture`).
   Split a function before it needs a comment to explain its sections.
3. **Simplest solution.** Do only what was asked. No abstraction, trait or option for one use.
   Check `std` and the crates already in the workspace before writing a helper. A new dependency
   is a decision to surface, not to make silently.
4. **Surgical changes.** Touch only what the task needs; mention unrelated problems, do not fix
   them in the same change.
5. **Verifiable goals.** A bug fix reproduces first (ideally a test). A UI change is looked at on
   phone, tablet and desktop, light and dark.
6. **Investigate before changing.** Read the file and how the codebase solves the same problem.
   Verify crate APIs against the locked version (docs.rs for that version, the vendored skills),
   not memory: Leptos 0.8 and Axum 0.8 differ a lot from older tutorials.
7. **One change, one purpose.** No mixing features, refactors and dependency bumps.
8. **Comments in English**, explaining why (constraints, invariants, quirks). Public items get a
   `///` doc; each module starts with a `//!` line saying what it owns. No commented-out code.
   Spanish appears only in user-facing strings (string literals, clap `about`/`help` attributes,
   Leptos `view!` text), never in a comment or doc comment, even where a tool reads doc comments
   as copy.

Hard failures: `unwrap()` in shipped code · a silent `#[allow]` (use `#[expect(…, reason = "…")]`)
· a layer doing another layer's job · user-visible copy duplicated instead of shared · an
unrelated refactor inside a focused change.
