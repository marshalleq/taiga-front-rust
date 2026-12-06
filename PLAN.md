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

**Phase 3 — the long tail (done, except importers)**
- Wiki (list, view, create, edit, delete).
- Profile (view/edit name, bio), notifications (list, mark read).
- Project settings: name/description, members (invite/remove by role),
  user story custom fields (admin-defined, OCC-versioned values — task/
  issue/epic custom fields follow the identical backend pattern but aren't
  duplicated yet), webhooks (add/remove/test).
- Importers (GitHub/Jira/Trello/Pivotal) — deliberately deferred, a
  product-scope decision (carry forward OAuth-credential-handling surface
  with a real history of secret-leak CVEs, or drop it) rather than something
  to decide unilaterally. Revisit when there's an answer.

**Phase 4 — cutover**

*Feature-parity checklist.* The plan's own principle was to check real
usage (access logs) rather than guess at the full upstream feature set —
no access to any deployed instance or its logs existed in this session, so
this checklist is risk-ordered by structural importance instead (what's
core to the daily edit/create/view loop vs. genuinely peripheral), built by
reading the real AngularJS source tree (`app/coffee/modules/`,
`app/partials/`), not by guessing. Treat the risk ordering as a starting
point to correct once real usage data exists, not as a substitute for it.

Core workflow (own project nav tabs, per `common/sections.coffee`, or the
per-sprint day-to-day view) — done: Timeline, Epics, Backlog, Kanban,
Issues, Wiki, Taskboard.

Done this phase:
- **Attachments** on user stories (`GET/POST/DELETE /userstories/attachments`,
  multipart upload). Task/issue/epic/wiki attachments follow the identical
  backend pattern but aren't duplicated yet.
- **Tags** on user stories (`TagsAndTagsColorsField`, flat name-only writes).
- **Issue and epic custom fields** — generalized the user-story
  custom-attributes code to a `kind` parameter instead of duplicating it.
  Task custom fields are still out: no task detail page exists to attach a
  values form to.
- **User settings** (lang/theme/timezone self-edit, free-form server-validated
  fields with no enumerated-choices endpoint).
- **The admin "values" editors** (`app/partials/admin/admin-project-values-*`):
  add/remove on the 8 status/points/priority/severity/type lookup lists
  (`userstory-statuses`, `task-statuses`, `issue-statuses`, `epic-statuses`,
  `priorities`, `severities`, `issue-types`, `points`). Editing an existing
  row's fields and reordering aren't built. Tags aren't a project-scoped
  lookup list server-side (just a free string on each item), so there's
  nothing to CRUD there.
- **Roles admin** (`admin-roles.jade`) — editing an existing role's member
  permission checkboxes via `PATCH /roles/{id}`
  (`MEMBERS_PERMISSIONS`/`permissions/choices.py`, a code constant safe to
  mirror client-side). Adding/removing a role itself isn't built.
  `ADMINS_PERMISSIONS` (project/member/role admin) aren't assignable per-role
  at all server-side, so there's no gap there.
- **Project profile/privacy** (`admin-project-profile`,
  `admin-project-restrictions`, `admin-project-default-values`): public/
  private toggle, "looking for people" + note, and the 8 `default_*`
  dropdowns for new-item defaults.
- **User-level**: project search (`GET /search?project=...`, scoped to one
  project, across epics/user stories/tasks/issues/wiki pages), discover
  (`GET /projects?discover_mode=true&q=...`, public projects visible to an
  anonymous user), per-user timeline (`GET /timeline/profile/{user_id}`,
  linked from the Profile page), and history as its own section
  (`GET /history/{kind}/{id}` without the `?type=comment` filter the
  existing Comments section uses, so plain field-change entries show too —
  added alongside Comments on user stories and issues; epics have neither,
  unchanged from before).
- **CSV export** (`admin-project-export`, `project-csv.jade`) for epics,
  user stories, tasks and issues, with regenerate/revoke controls.
  `taiga-back`'s csv actions are `AllowAny` — the uuid in the link is the
  credential, not a login — so a leaked link needs revoking, not just a
  password change; the UI says so next to the links.
- **Per-role story-point estimation** (the `RolePoints` junction table) —
  a user story's `points` field is `{role_id: points_id}`, one entry per
  "computable" role, auto-created server-side on first save. One dropdown
  per role on the user story page, sourced from the project's Points
  definitions list.
- **Swimlane list admin** (add/remove) — `GET/POST/DELETE
  /swimlanes?project=...` is plain CRUD, a real backend distinct from the
  Kanban-board layout change below. Renaming an existing swimlane isn't
  built. Deleting when more than one swimlane remains requires picking
  another to move that swimlane's stories to first (`moveTo`); deleting
  the last one doesn't.

Still missing:
- **Kanban board grouped into swimlane rows** — the swimlane *list* is now
  admin-editable (above), but the Kanban board itself still renders one
  flat column per status; it doesn't group stories into swimlane rows at
  all. This is a genuine layout/rendering change to the Kanban page, not a
  missing endpoint, and bigger than everything else on this list — it
  deserves its own scoping pass rather than being treated as the next
  quick slice.
- **Task custom fields** — blocked on a task detail page existing; today
  tasks are inline rows only (on the user story page and the taskboard).
- **Ownership transfer** (`admin-project-change-owner`) — `taiga-back`'s
  `transfer_request`/`transfer_start`/`transfer_accept`/`transfer_reject` is
  a real email-token round trip (the recipient needs a token mailed to
  them), not a plain form a UI can complete end-to-end alone.
- **Third-party repo integrations** (bitbucket/github/gitlab/gogs commit/PR
  linking — distinct from webhooks, already done) — real but narrow
  audience; natural to defer alongside the importers decision, for the same
  reason (OAuth-credential surface).

*Cutover mechanics, once the checklist above is acted on:*
- Swap `taiga-docker`'s `taiga-front` service image, keep the old one tagged
  for rollback. Outward-facing (changes what a real deployment serves) —
  needs an explicit go-ahead before merging, not before scoping or opening
  the PR.
- Archive (not delete) the AngularJS `taiga-front` repo once the swap is
  live and stable, not before.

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
