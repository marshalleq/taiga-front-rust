# Migration plan: taiga-front (AngularJS) → taiga-front-rust (Dioxus/WASM)

## Why

AngularJS is permanently end-of-life — there is no future version to migrate
to. Every fix so far has been a patch on a dead framework. The actual fix is
a rewrite. Scope call: Rust/WASM via Dioxus, talking to the unchanged
`taiga-back` REST API. See `README.md` for why Dioxus specifically (and why
not Leptos, which this started on before a maintenance-status finding changed
the call).

## Approach

- **Strangler, not big-bang.** `taiga-front` (AngularJS) keeps running in
  production via `taiga-docker` until this reaches rough parity. No forced
  cutover date.
- **Vertical slices, not horizontal layers.** Each phase ships complete,
  working pages (API calls + UI + routing), not "the API client" then "the
  components" then "the pages".
- **Same backend, unchanged.** No new server, no GraphQL layer, no BFF — this
  only replaces what currently runs in the browser.
- **Carry the CI/Docker/security pattern over exactly**, as already done in
  phase 0: `cargo check` + `clippy -D warnings` as a required check, Docker
  build + Trivy gate (`anchore/scan-action`, high+, fixable only), weekly
  rebuild + GHCR publish. Every repo in this org follows this; this one is no
  exception.

## Phases

**Phase 0 — scaffold (done, this commit)**
Dioxus CSR web app, login, `/projects` list, runtime-configurable API URL,
full CI pipeline.

**Phase 1 — read-heavy core (done)**
- Project detail shell (nav, members list). Settings page not built — nothing
  to show read-only yet since there's no write path either; revisit in
  Phase 2/3.
- Backlog: sprint list, unscheduled user story list, read-only.
- Kanban board: columns (from the project's `us_statuses`) + cards, read-only.
- Issue list + issue detail, read-only.

Verified by `cargo check`/`clippy -D warnings`, a Docker build, and the smoke
test against the running container. Not verified: actual UI behaviour against
a live `taiga-back` and a browser — neither was available in this session, so
the exact JSON shapes came from reading the real `taiga-back` serializers
(`ProjectDetailSerializer`, `UserStoryListSerializer`, `MilestoneSerializer`,
`IssueListSerializer`) rather than a live request/response.

**Phase 2 — the write paths that matter day-to-day (done)**
- Create/edit/delete: user stories, tasks, issues. Comments on all three (a
  PATCH with a `comment` field — there's no separate comment endpoint).
- Kanban drag-and-drop: dropping a card on a column PATCHes its `status`;
  `taiga-back` auto-places it at the end of that column itself (verified by
  reading `userstories/api.py`'s `pre_save` reorder hack), so the client
  never needs to compute `kanban_order`.
- Backlog drag-and-drop: dropping a story on another row PATCHes
  `backlog_order` to that row's index; `taiga-back` shifts every other
  story's order server-side (verified by reading
  `services/bulk_update_order.py`'s `apply_order_updates`), so a single
  PATCH is enough — no bulk-reorder endpoint needed.
- Epics: list, detail, create/edit/delete, link/unlink user stories (by id —
  no story-search picker; that's cosmetic, left for Phase 3).

Not done, by choice, as not core to "the write paths that matter day-to-day":
points/estimation, swimlanes, tags, attachments, custom fields, a user-story
search picker for epic linking. Verified by `cargo check`/`clippy -D
warnings`, a Docker build and the smoke test — not against a live
`taiga-back`/browser (none available this session); shapes came from reading
the real serializers/viewsets/services, not from live requests.

**Phase 3 — the long tail**
- Wiki (list, view, edit).
- Admin/settings pages (project settings, memberships, custom attributes,
  integrations).
- Profile, notifications, timeline, discover/search, attachments.
- Importers (GitHub/Jira/Trello/Asana) — or a deliberate decision to drop
  them, since they're the source of several of this org's past CVEs
  (OAuth-secret-to-stdout, clear-text logging) and see little real use.

**Phase 4 — cutover**
- Feature-parity checklist against what's actually used (check access logs,
  not the full upstream feature set — no one's using half of this).
- Swap `taiga-docker`'s `taiga-front` service image, keep the old one tagged
  for rollback.
- Archive (not delete) the AngularJS `taiga-front` repo once stable.

## What this explicitly does not do

- No pixel-for-pixel UI clone. Re-implement the workflows, not the DOM.
- No feature parity with modules nobody uses (check before building, not
  after).
- No new backend. If a gap needs a new API endpoint, that's a `taiga-back`
  PR, reviewed on its own.

## Resuming this

Each phase is its own set of PRs against `main`, following the same
PR/CI/merge pattern as every other repo in this org (standing permission
already covers that). Pick up at whichever phase's checklist is incomplete;
there's no hidden state beyond what's in this file and the repo itself.
