# taiga-front-rust

A from-scratch replacement for [`taiga-front`](https://github.com/marshalleq/taiga-front)'s UI, which
is stuck on AngularJS — a framework that has no future releases, so patching
its CVEs is the best that's possible, not a real fix. This rewrites the UI in
[Dioxus](https://dioxuslabs.com) (Rust, compiled to WebAssembly), talking to
the existing, already-hardened `taiga-back` REST API unchanged. No backend
changes, no new server: today this ships only as a web SPA, same shape as the
app it replaces — see "Why Dioxus" below for why it's not locked to staying
that way.

## Status: Phase 4 — cutover scoping (Phases 1-3 done, bar one deferred item)

Working today:
- Login against a real `taiga-back` (`POST /api/v1/auth`), token kept in `localStorage`.
- Every core project nav tab from the real AngularJS app: Timeline, Epics, Backlog, Kanban, Issues, Wiki — plus the Taskboard (per-sprint task view, reached from a Backlog sprint row).
- Full CRUD + comments on user stories, tasks and issues. Drag-and-drop on Kanban (column = status) and Backlog (reorder) and Taskboard (column = status).
- Wiki: list, view, create, edit, delete.
- Profile (view/edit name, bio, lang, theme, timezone) and notifications (list, mark read).
- Project settings: name/description, members (invite/remove, role picker), user story/issue/epic custom fields (admin-defined, OCC-versioned values — task custom fields are out, since there's no task detail page to attach a values form to), webhooks (add/remove/test), the 8 status/points/priority/severity/type lookup lists (add/remove), swimlane list (add/remove), roles (editing an existing role's member permission checkboxes), profile/privacy (public/private, "looking for people", default values for new items), CSV export (epics/user stories/tasks/issues, with regenerate/revoke link controls).
- Attachments (multipart upload), tags, and per-role story-point estimation on user stories.
- Project search, discover (browse public projects), per-user timeline, and a full history section (not just comments) on user stories and issues.
- Runtime-configurable API URL via `TAIGA_API_URL` (same `conf.json` pattern as `taiga-front`, so the same image works against any backend).
- Full CI gating every merge and publish — see "Testing & CI" below for exactly what runs and why.

Not done, deliberately or still open — see `PLAN.md`'s Phase 4 checklist for the full list: grouping the Kanban board into swimlane rows (the swimlane *list* is admin-editable now, but the board itself doesn't group by it - a genuine layout change, not a missing endpoint), task custom fields (blocked - no task detail page), ownership transfer (blocked - needs a real email-token round trip), third-party repo integrations (deferred alongside the importers decision). The GitHub/Jira/Trello/Pivotal importers are a deliberate product-scope deferral, not a gap: they carry a real history of secret-leak CVEs, and whether to carry that surface forward at all is a decision still pending.

Every request shape (required/optional fields, how `comment` added to a PATCH becomes a history entry, how `backlog_order`/`kanban_order`/taskboard `status` reorder or move server-side, which custom-attribute-values resource enforces `version` and which doesn't) was taken from reading `taiga-back`'s actual serializers, viewsets and services — not from a live request, since no running `taiga-back` or browser was available in any session so far. Treat it as compile-and-build verified (`cargo check`, `clippy -D warnings`, a Docker build, and the smoke test all pass), not UI-verified, until someone has clicked through it against a real backend.

## Testing & CI

Every change goes through the same pipeline ([`.github/workflows/docker-publish.yml`](.github/workflows/docker-publish.yml)) before it reaches `main`, and nothing is published to GHCR without passing all of it:

1. **Lint the workflow itself** (`actionlint`) — catches a broken CI config before it can silently stop protecting anything else.
2. **Compile and lint the actual Rust source** against the real `wasm32-unknown-unknown` target, inside a clean `rust:1-slim` container rather than a developer's own machine: `cargo check`, then `cargo clippy -- -D warnings` — every clippy warning fails the build, it's not a suggestion.
3. **Build the real Docker image**, the same way it will ship. A run that can publish (a merge to `main`, the weekly rebuild, or a manual kick) always builds from scratch with no cache, specifically so a stale cached layer can never hide a base-image security fix from a published tag. A pull-request build, which is never published, is the only case allowed to use the cache, purely for speed.
4. **Smoke-test the built image** by actually starting the container and hitting it over HTTP: confirms it serves the app shell, that `conf.json` carries a real `apiUrl`, and that the page's own JS bundle genuinely loads a `.wasm` file. This catches "it compiled but doesn't boot" failures a compile check alone can't see — see [`.github/scripts/smoke-test.sh`](.github/scripts/smoke-test.sh).
5. **Scan the built image for vulnerabilities** (`anchore/scan-action`, Trivy-based) and fail the build on any high-or-critical CVE that has a fix available — a vulnerable base image doesn't pass just because the app code does.
6. **Only then does it publish.** A separate job, gated on every step above passing, pushes the *exact* image artifact already built and tested — never a second, different rebuild — to `ghcr.io`, tagged both `latest` and with its commit SHA.

On top of that, the **whole pipeline reruns every week** (Sundays, regardless of code changes), so a fix that lands in the upstream base image after the last release still gets picked up and republished without anyone having to notice and ask for it.

One honest caveat: this is a private repo without GitHub branch protection turned on, so merging past a red run isn't technically blocked by GitHub itself — the discipline is that nothing in this project's history has ever merged without this pipeline going green first.

## Running it locally

```sh
cargo install dioxus-cli
rustup target add wasm32-unknown-unknown
dx serve --platform web
```

By default it talks to `/api/v1` (set up a dev proxy, or point `taiga-back`
at the same origin). In Docker, point it at a real backend with `TAIGA_API_URL`.

## Why Dioxus, not Leptos

The web rewrite was prototyped first in Leptos — it compiled, built, and
worked. Two things changed the call before anything shipped:

- **Leptos's own maintainer announced (May 2026, [leptos-rs/leptos#4707](https://github.com/leptos-rs/leptos/issues/4707))
  that the project is now lightly maintained** — feature-complete, no major
  new development planned, less engagement on issues and PRs going forward.
  That's a real risk for a framework this rewrite would depend on for years.
- **Dioxus is the actively-developed option** (0.7 stable, 0.8 already in
  alpha, roughly 1.8x Leptos's GitHub stars) and has a real path to native
  Android/iOS builds from the same component code — not spun up for this
  project, but genuinely open if it's ever wanted, since it costs nothing to
  keep that door open: the UI code is ordinary Dioxus components either way,
  the API layer (`src/api.rs`) has no platform-specific calls in it, and the
  one piece that is web-only today — reading `TAIGA_API_URL`/the auth token
  via `web_sys`/`localStorage` — is a small, swappable layer, not something
  baked through every page.

Caveat, for the record: Dioxus's web-SPA story is younger and less
battle-tested than Leptos's. That's a real trade-off against the maintenance
risk above, not a free win — worth revisiting if Dioxus itself stalls.
