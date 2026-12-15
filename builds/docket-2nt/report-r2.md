# docket-2nt — Below the queue

Branch `feat/docket-2nt-approved-work`, clean at `96cb2961b7523c82f867b7808bf0d7a973ededb7`. No push, PR, merge or ticket close. No terminals started, no windows opened. The main-checkout ticket is in progress.

Work approvals now lists unfinished approved tickets below the queue, including stalled and blocked work. The count and disclosure belong to each project; the default is open. Existing Stalled and foreign-blocker diagnostics remain. Building rows explain why both controls are locked. Inherited-only rows name the epic and offer parking but not direct removal. Successful changes and Undo use the coordinator wake route. No CLI or UI-control command was added.

## Coordinator review follow-up

Merged the integration branch through `8af14f3` using the authorized recovery after the missing blocker was published. No ticket diff against integration. Kept the merged design callouts, review pickup, navigation and tests. The first regression run failed with `test-6 both building and stalled`. Stalled previously trusted missing terminal detail over a live ID. The window now uses the live ID reading for stalls, pills and action availability. An unavailable reading says **Build state unknown** and locks both actions. The headless regression installs a partial snapshot and a failed snapshot through the normal window path.

Ready, Building and Blocked use the Board colour function. Held and Waiting on you use the attention colour. The disclosure uses the shared Down/Right icons. The old fixture supplied plain “View step” text in a hold, not a step. The new fixture creates an actual disposable owner step and checks the accent **View step →** link. In `undo1198/after.png` only test-10 remains stalled; test-6 and test-11 are yellow Building rows with locked actions. `studio658/after.png` shows the red blocked pill and blocker title.

## Spec changes for the owner

`docs/specs/docket.md` narrows the previous ban on Undo restoring a revoked Go. Only the current window receipt for Remove Go or Move to Backlog in Approved can restore that exact mark and the prior ticket contents. Ordinary Timeline, Backlog and epic-close receipts cannot do this. Remove Go falls back to an eligible epic or automatically parks; Move to Backlog always parks. The receipt explains the result. The coordinator confirmed this interpretation and keeping the diagnostics above Approved.

## Try it

From `/home/rpmessner/dev/utils/docket-approvedwork`, run:

```sh
export CARGO_BUILD_JOBS=4 RUST_TEST_THREADS=4
export DOCKET_APPROVED_FIXTURE="$(mktemp -d)"
nice -n 19 /usr/sbin/mise exec -- cargo test --locked -p docket-window --lib approved_work
nice -n 19 /usr/sbin/mise exec -- cargo test --locked -p docket-core --test go approved_work
printf '%s\n' "$DOCKET_APPROVED_FIXTURE"
```

The fixture creates and seeds two temporary Git stores, clicks both actions and Undo, checks the saved mark and renders PNGs. Expect three window and four core tests to pass. No external database, web preview, unit, owner, URL, walkthrough JSON, recording command or video: this is a native GPUI app and the brief requires offscreen checks only.

For manual close-out on a disposable project: approve a ticket, leave Work approvals and come back. Expand Approved if necessary. Move it to Backlog: the count drops and the line offers Undo. Undo returns the ticket with its original approval. Remove Go on a direct-only ticket also parks it; if an epic covers it, the line names the epic. Collapse, switch projects and return: only this project's section stays collapsed.

## Evidence

Under `/home/rpmessner/dev/utils/docket/builds/docket-2nt/evidence/`. Each directory contains `before.png` and `after.png` (2× native captures); 1198 folders also contain `pane.png`, the right pane from a 2398-wide 50:50 split, cropped and downsampled to 1198. The ordinary 1198 window shows the board too. All eight pairs were rendered again. `before.png` shows the merged build before the review fixes, `after.png` the fixed build, and `original.png` retains the pre-feature baseline. The updated fixture also sets capacity, supplies a real step and shows a blocked beta ticket. Inspected all eight pinned `below.png` references from `d2e0e1a94d4c8560a05f8fb148bed5d7a13dc260` and the rendered captures. The fixtures use alpha/beta and include long titles and 12 tickets per project. They are not literal copies of the mockups: the live layout includes app chrome, existing Stalled diagnostics and four awaiting rows.

| Change folders | Check |
| --- | --- |
| `queue658`, `queue1198` | Collapsed Approved 7 below the decisions |
| `approved658`, `approved1198` | Open by default; Ready, Building, Held, design question, Waiting on you; disabled controls and lock reason |
| `undo658`, `undo1198` | Approved 6, parked test-5, result and Undo |
| `studio658`, `studio1198` | Second project opens independently while first remains collapsed |

## Review against 74467a67e0c00092571820170fa5e148ebab8a18

- Standards: extended the decision table with a building refusal, used a separate disclosure machine and the existing per-project panel. Extracted the Tab handler and blocked-work collection to keep the panel under the lint limit. No new lint exceptions or protected changes.
- Spec: fixed keyboard activation after the failing Tab/Enter test and tested that Questions retains its focus order. Confirmed the complete Approved list rather than only the ready queue. Checked the exact result line, Undo and second project. UX affordance review: controls remain visible without hover, approval stays primary, disabled actions have text explanations. Changed Held and lock text from ready-green to yellow. On review, corrected the Ready and Building colour assignments and the disclosure icon. PR 186 is now merged: the broader design notice and its question route are retained. The existing `design_pickup_rows` and new approval tests pass.
- Risk: the original inherited fallback could accept Undo after a newer direct grant had already been removed. Reproduced in `approved_work_rejects_replaced_and_removed_mark_even_when_inheritance_matches`, then guarded the unchanged-ticket case with the Go directory revision. This can conservatively expire a receipt on unrelated Go writes. Snapshot checks under the existing write and store locks protect the affected ticket bytes, mark and inherited source. Added an epic test proving a building child blocks the write and a later child edit blocks Undo. Existing mark/ticket formats unchanged. No new agent command.

Not verified: live coordinator delivery, physical keyboard or desktop, or owner data. Build checks use the window's current live snapshot (status fallback when unavailable), not an atomic reservation against a future terminal launch. No owner store was exercised.

## Commits and gate

- `e2d1db6` guarded withdrawal receipts, core tests and spec
- `960a4a8` section, controls, wake routing and headless fixtures
- `7d9ccdf` epic regression and full-width pane coverage

- `78abcc0`, `84b8bb5` integration and ticket-fix merges
- `96cb296` shared build reading, state colours, disclosure icon and regression fixtures

`git diff 8af14f3...HEAD --check` clean. Main checkout `docket check`: valid, 0 errors, 10 warnings. `nice -n 19 env CARGO_BUILD_JOBS=4 RUST_TEST_THREADS=4 scripts/gate.sh` exited 0. Full log: `/home/rpmessner/dev/utils/docket-approvedwork/.pi/gate-r3.log`. Rust result lines sum to 714 passed, 0 failed, 0 ignored including the boundary rerun. Output included missing-evidence and missing-recommendation CLI warnings. Final checks:

```text
advisories ok, bans ok, licenses ok, sources ok
lint floor ok (68 entries, 6 crates)
crates/docket-platform/tests/boundary.rs: OK
test tests::platform_names_stay_in_platform ... ok
text guard ok (718 tests, 0 expectations)
Ran 10 tests in 0.268s
OK
```
