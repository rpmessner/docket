# docket-vpx — main checkout required for Go and Backlog decisions

Branch `fix/docket-vpx-refuse-revoke-in-worktree`, HEAD `90c8b44fa49b35b9434702617f388ddc91aaf27e`. `4022692` CLI guard, scratch contracts, spec, README and help; `43fedfa` test lint fix; `90c8b44` merged updated integration `4c15960` (Mac docs and records only). No push, PR, installation or ticket closure. Pre-existing local change to `tickets/docket-vpx.md` left untouched and uncommitted. Ticket claimed in main. No terminals or windows started.

The CLI checks the discovered checkout against `Repository::main_checkout` before loading tickets or taking write locks. Linked invocations exit 2 with the main path and the original command, quoting arguments for the shell. Nine routes:

- `go ID --owner`, `go ID --clear --owner`, `go --migrate --owner`. Approval previously reopened only the linked copy of a parked ticket and wrote a shared grant, leaving a mark on main's Backlog copy. Migration also publishes shared marks from local files.
- `triage ID park|bring-back|close-stale|still-wanted --owner`. Even Still wanted can park an unmarked legacy ticket during reconciliation.
- `check --clean-go --owner` (formerly refused only when cleanup found candidates) and `park-unmarked` (local repair, no grant changes).

Read-only triage, normal linked close, and the existing main-only `check --clean-closed ID` handoff are unchanged. Window confirmed by reading: onboarding requires a main checkout (`docket-core/src/onboarding.rs:72`); `docket-window/src/model.rs:361` loads configured roots, not the invoking terminal's cwd. Drawer and Backlog use core directly. A hand-written config pointing at a linked root is not normalized by the loader; the guarantee is for onboarded main roots, not arbitrary manual config. No change to window or core APIs.

## Evidence and review

Against `b7c4fcc7fb5684e7d854cc3fe94c9cbf4dc190e4`, in session:

- **Standards:** fixed Clippy similar-names (`clear` vs `clean`); no open findings. No protected changes or new state transitions.
- **Spec:** the old linked-close test reproduced main's missing-Go warning. The new CLI test failed before the change on approval (0 instead of 2). Now all nine refusals from a nested directory in a real detached worktree preserve both ticket trees and the shared store, including first grant with no store. Tests check the retry command including an apostrophe and dollar sign. Main edits and legacy repair pass. No open findings.
- **Risk:** updated the competing-grant test to race two authorized main writers and account for checkout lock contention. Shared hold visibility, clone isolation, stale cleanup and linked close still pass. The CLI rejects before any mutation; no wire, lock or storage changes. No open critical or important findings. Manual window config outside onboarding not tested.

Main `docket check` valid, no errors; last warning `docket-qki: claimed, nothing running`. No remaining build work. Coordinator owns publication and closure.

## Try it

From this build checkout, these commands create their own scratch repos and real worktrees. Expect both to pass. No web preview, database or recording applies.

```sh
nice -n 19 env CARGO_BUILD_JOBS=4 RUST_TEST_THREADS=4 cargo test -p docket-cli --no-default-features --locked --test write linked_close_keeps_main_approved
python3 crates/docket-cli/tests/commands.py "$PWD/target/debug/docket" Commands.test_linked_owner_edits_require_main Commands.test_linked_store
```

## Final gate

`nice -n 19 env CARGO_BUILD_JOBS=4 RUST_TEST_THREADS=4 scripts/gate.sh` exited 0 after the integration merge. 507 passing Rust test results including the boundary rerun, 0 failed, 0 ignored. Full output `/tmp/docket-vpx-merged.log`.

```text
advisories ok, bans ok, licenses ok, sources ok
lint floor ok (68 entries, 6 crates)
crates/docket-platform/tests/boundary.rs: OK
test tests::platform_names_stay_in_platform ... ok
text guard ok (509 tests, 0 expectations)
..........
----------------------------------------------------------------------
Ran 10 tests in 0.299s

OK
```
