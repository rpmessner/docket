## Goal
Finish docket-4bo.16 on the same branch: the window half of the owner's pick, Same, marked. Your core checkpoint (`dc5f742`, `136b918`, `a0016fa`) is reviewed and stays; a design-picked ticket publishes with its pictures, so it goes out with this half as one pull request.

## Read first
- Your own report `builds/docket-4bo.16/report-r2.md` in the main checkout `~/dev/utils/docket`, section "Remaining / not verified": items 1 to 3 are this run's scope.
- The round-two brief `builds/docket-4bo.16/brief-r2.md` there (the pick, the control table scope, the evidence format) still holds.
- The pictures on `pr-assets` at commit d94e10a, `docket-4bo.16/<change>/same-marked.png` for far-go-658, far-go-1198, far-limits-658, far-limits-1198, far-triage-658, far-triage-1198.
- Base tip is 8f5b4ea (already merged on your branch); three more pull requests (269 Dock launch, 270 local terminals in `herdr.rs`, 271 swipe trace) will land on it soon. Merge the tip again before your final gate.
- The `tdd` skill.

## TDD seams and other skills
- A far-only presentation model built from the far snapshot feeds the local Go/reader, footer limit control and Timeline triage rows through a seam; local behaviour stays byte-identical, proven by the existing local tests.
- Rendered tests at 658 and 1198 for the six changes; rows in the row size table; Tab order matches local.
- The persistent "Actions apply to NAME only." line; receipts that name the machine; Keep in Backlog disabled with the shared line; offline, busy and error states disable controls with a reason and never fall back to the local checkout; exact preview and confirm for Approve all ready; window-scoped Undo; a lost reply reconciled by lookup, never replayed.
- R13b: after a far write the window asks the far docket to recheck and deliver its notices once (deduplicated), and the desktop alert here names the machine.

## Decisions already made
- Same, marked. The rest of the far tab's layout is docket-21m, not this ticket.
- No remote Keep, finished-epic close, owner-request Undo or pull approval.

## Scope and boundaries
- Allowed: the far presentation model, seams in local components, the far views in `crates/docket-window/src/machines/`, R13b notify, and their tests. Keep `crates/docket-cli/src/ui*` and `crates/docket-core/src/herdr.rs` untouched (269 and 270 change them).
- Fake far machines and scratch stores only; never contact a real far machine or use the owner flag against the real store. Never push, open a pull request, close a ticket, or touch the owner's live window or records. If a guard blocks a command, ask me, never retry in another shape. Do not copy ticket files into the worktree.
- If this still does not fit, stop at a clean green point and report what remains.
- Questions to me as `[docket-4bo.16 question] ...` with `hc send t1fx`.

## Design
docket-4bo.16 docket-q-126111732cc60ad6 dd95253dd0aba1cf2268cccc0e91ddaaa074373a2738fafcec9347725c8f043f Same, marked

## Browser checks
None.

## Done when
- `CARGO_BUILD_JOBS=2 RUST_TEST_THREADS=3 nice -n 19 scripts/gate.sh` exits 0 after merging `origin/feat/docket-dnc.37.3-split-desk`, the worktree is clean and committed, before and after captures through `Request::Shot` with the round's studio_mac data are in the main checkout under `builds/docket-4bo.16/evidence/` as `<change>-before.png` and `<change>-after.png` for the six changes (for far-limits and far-triage, before is today's far tab at that width) with `manifest.json` of the form `[{"change":"docket-4bo.16/far-go-658","before":"far-go-658-before.png","after":"far-go-658-after.png"}, ...]`, and the report covering both halves (what changed, operations and refusals, tests, differences from the picture, review, Not verified, and the owner trial with disposable tickets on work_mac as one exact step) is sent as `[docket-4bo.16 report] PATH`.
