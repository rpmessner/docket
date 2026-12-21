# docket-4bo.16 — partial: far writes and receipts only

The core and CLI checkpoint is green. The ticket is **not ready to close**. I stopped at the core boundary allowed by the brief rather than start a partial window implementation. No visible change yet.

Branch `feat/docket-4bo.16-far-go`: `dc5f742` adds the executor, snapshot and tests; `136b918` fixes review findings and adds refusal tests; `a0016fa` merges `origin/feat/docket-dnc.37.3-split-desk` at `8f5b4ea`. Clean worktree. No push, PR, real machine contact, owner-store action, scratch window or child terminal.

## What works

`crates/docket-core/src/repository/write/remote.rs` shares locked writers with the local path. `remote/actions.rs` uses the existing installation reservation, digest, replay and lookup. Restoration data stays in the private receipt book. A lost completion without proof stays pending; no automatic replay.

- Each repo's optional `sections.approvals` carries a work version, ready IDs, proposal IDs with eligible epic child sets, live ticket IDs (null if unknown), and separate `repo`/`global` limit values and versions. Treat absent approvals as unavailable. The work version covers all ticket hashes, decisions, kept marks, conflicts and work/build state. This deliberately invalidates previews and Undo on unrelated ticket edits too.
- `mark_go` targets a ticket; a deferred approval reopens and marks together. `batch_go` uses target `ready` or `selected` and the same scope in args, or target epic ID and scope `epic` with child IDs. Ready and epic require exact membership. Duplicate IDs, incomplete proposals and ineligible selections cannot publish.
- `clear_go` requires a direct grant. `park_ticket` accepts an optional one-line reason; approved work uses withdrawal. `bring_back` without epic approval can leave work in Backlog, as locally. `still_wanted` and `close_stale` use triage. Open children prevent stale close. Unknown builds refuse work edits. Active builds guard removal, parking and Undo.
- `undo` uses the original target, project, confirmed post-version and `args.receipt` request ID. Only batch/triage edits have restoration data, not withdrawal or limits. The window must retain and offer only its own eligible IDs. The far side checks the saved record, version, ticket bytes and grant times; it has no separate window identity in R11.
- `set_limit` targets `limit`, project key or null, `args.limit` integer or null. Zero pauses. Unknown counts do not prevent changing limits. The old setting is checked under the relevant writer lock.

## Evidence

Initial scratch CLI test failed on the missing approvals snapshot. The child-close and incomplete-proposal regressions first returned pending instead of refused. Final `CARGO_BUILD_JOBS=2 RUST_TEST_THREADS=3 nice -n 19 cargo test -p docket-cli --no-default-features --locked --test remote far_work`: 8 passed, 0 failed. Tests run separate command processes against disposable Git repos, config and fake hc. They check duplicate replies and lookup after restart, changed versions, ID reuse, active/unknown builds, membership changes, replacement marks, later ticket edits, inherited grants, triage and both limits.

Final `CARGO_BUILD_JOBS=2 RUST_TEST_THREADS=3 nice -n 19 scripts/gate.sh` after merge: exit 0. Full log `.pi/gate-final.log` in the build worktree. Window: 592 passed, 0 failed. `advisories ok, bans ok, licenses ok, sources ok`; `lint floor ok (68 entries, 6 crates)`; `text guard ok (993 tests, 0 expectations)`; Python 10 and 3 tests OK. Test output includes missing evidence/recommendation warnings. Main checkout `docket check`: valid, no errors, 83 warnings. `git diff --check` clean.

## Review notes

Reviewed against `75fe1c4d00e4e142cb0870549e49fe04338ab02a` in this session.

### Standards

Shared the existing writer bodies and owner checks rather than duplicating transitions. No new lint exceptions. Most churn in batch, withdrawal and triage is unindenting the locked bodies. No open standards blocker identified.

### Spec

Fixed the child-close and incomplete-proposal refusal cases in `136b918`. Important open gap: the whole Same, marked window and R13b are still missing. No picture parity claim. No owner-request Undo, finished-epic close, remote Keep or pull approval added.

### Risk

Fixed an extra config read: the remote check now uses the document being edited, and the local setter keeps its original behavior. Added explicit live membership to the digest even when graph state hides a build. Tested replacement grant timestamps and later file edits: `selected_undo_cannot_remove_a_replacement_grant` and `triage_and_stale_undo` passed. No process-kill fault injection or real network tests. Unknown publication can remain pending indefinitely. The snapshot is not yet a complete presentation model.

## Remaining / not verified

1. Feed shared Go/reader, footer and Timeline controls from a far-only presentation model. Include proposal text and grouping, build counts/stalls and triage dates. Preserve project selection, navigation, counts, keyboard order and local behavior. Add the persistent machine line, named receipts, disabled Keep with shared explanation, and offline/busy/error states with no local fallback. Wire exact preview, confirmation, window-scoped Undo and lost-reply reconciliation.
2. Implement R13b rechecks, bounded far notify, deduplication and local machine-labelled desktop alerts. Current work confirmations report notice none.
3. Run rendered tests, row-size checks, Tab checks and Request::Shot before/after captures for go, limits and triage at 658 and 1198 with the round's studio_mac data. No evidence manifest or screenshots produced. Re-run the gate on the then-current integration tip.

## Try it

No browser preview, walkthrough, seed database or recording applies to this core-only checkpoint. Run the focused test command above. Future owner trial, **not runnable yet**: on the work_mac tab with a disposable repo containing only two ready disposable tickets, choose Work approvals → Approve all ready, verify the two IDs, confirm, then Undo on the work_mac receipt and verify both return to the ready list while Local stays unchanged.
