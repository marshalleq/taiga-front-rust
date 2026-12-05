# taiga-front-rust

A from-scratch replacement for [`taiga-front`](https://github.com/marshalleq/taiga-front)'s UI, which
is stuck on AngularJS — a framework that has no future releases, so patching
its CVEs is the best that's possible, not a real fix. This rewrites the UI in
[Dioxus](https://dioxuslabs.com) (Rust, compiled to WebAssembly), talking to
the existing, already-hardened `taiga-back` REST API unchanged. No backend
changes, no new server: today this ships only as a web SPA, same shape as the
app it replaces — see "Why Dioxus" below for why it's not locked to staying
that way.

## Status: Phase 2 — the write paths that matter day-to-day

Working today:
- Login against a real `taiga-back` (`POST /api/v1/auth`), token kept in `localStorage`.
- Projects list, project detail (members), backlog, kanban board, issue list/detail, epic list/detail.
- **Write paths (Phase 2):** create/edit/delete user stories, tasks and issues; comments on all three; kanban drag-and-drop (drop a card on another column to change its status — it lands at the end of that column, matching how `taiga-back` already auto-places a story when its status changes); backlog drag-and-drop reordering (drop a story on another row to move it to that position); epics (create/edit/delete, link/unlink user stories by id — no story picker UI yet, see below).
- Runtime-configurable API URL via `TAIGA_API_URL` (same `conf.json` pattern as `taiga-front`, so the same image works against any backend).
- Full CI: `cargo check` + `clippy -D warnings`, Docker build, smoke test, Trivy-gated (`anchore/scan-action`, high+, fixable only), weekly rebuild, GHCR publish — mirrors every other repo in this org.

Not done, deliberately (smallest complete slice, not the whole Phase 2 checklist pixel-for-pixel):
- No story picker when linking an epic to a user story — you type its id. A real picker is Phase 3 polish, not core write-path functionality.
- No points/estimation UI, no swimlanes, no tags, no attachments, no custom fields.
- Wiki, admin/settings, profile/notifications, a mobile build. See `PLAN.md`.

Every write-path request shape (required/optional fields, how `comment` added to a PATCH becomes a history entry, how `backlog_order`/`kanban_order` reorder siblings server-side) was taken from reading `taiga-back`'s actual serializers, viewsets and services — not from a live request, since there was no running `taiga-back` or browser available to click through this in this session. Treat it as compile-and-build verified (`cargo check`, `clippy -D warnings`, a Docker build, and the smoke test all pass), not UI-verified, until someone has clicked through it against a real backend.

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
