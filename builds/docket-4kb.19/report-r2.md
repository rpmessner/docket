# docket-4kb.19 — Column

Captured: 1ac434d970db6621fd9838393bb47fb98e8b1997 → d6bb86c49dda9ab2f710c6b694a569fb509f3bd2

Branch `feat/docket-4kb.19-triage-column`, clean. Commits `b1ebe7b` (controls and measurements), `5d97c9c` (preserve primary tab order; split-pane check), `d6bb86c` (merge integration through #242). No push, PR or ticket close.

Hover or focus shows Still wanted, Move to Backlog and Close as stale next to idle time. The title yields, not the day strip. The reason, confirmation and shared Undo receipt sit below the strip. Graph batch Undo uses the same receipt. Timeline, Board, Backlog and Work approvals use Rail Copy number, with no hidden slot and 1.5 s Copied feedback. List and other copy consumers keep their former controls.

## Evidence and differences from Column

- `builds/docket-4kb.19/evidence/triage-658/{before,after}.png` — 658 × 940.
- `builds/docket-4kb.19/evidence/triage-1198/{before,after}.png` — 1198 × 897.

Whole windows, 1×, `Request::Shot` with the server's capture-motion guard. Same 33-ticket fake history, 160-character title and `docket-dnc.37.17` in both. Both runs actually park `docket-v2m.1` in a disposable Git repo. Before uses the integration sources and the same fixture with the prior button target and focus reveal, since the old snapshot did not retain hover. After retains the mouse hover.

Every difference from the picks: both widths show Local **26+** instead of **27+** (slightly wider badge/container) and Backlog **(1)** instead of no count because the fixture now records the move. At 1198 the integrated #241 icon and 9+ badge replace the Show decisions text button. ImageMagick RGB differences confined to the header: 215×114+118+15 and 1069×81+118+15 respectively. Timeline pixels match both picks.

## UX critique

Composition: major occlusion fixed. The old opaque block hid all 340 px of the narrow strip and the rightmost 380 px of the wide one. Balance, spacing, rhythm and grouping pass: 32 px targets with 4 px gaps, all days aligned, no hover height change. Affordance: buttons and receipt are distinct, Undo is explicit, close has a cross and a separate confirmation. Minor discoverability tradeoff: layers alone does not say Backlog; the named pointer and keyboard tip supplies the words. Brand lens skipped (no brand documents).

## Standards

Reviewed in-session against `2fd6f308348f421de606d9f0131b70f93299d91e`, separating merged integration changes from the 14 ticket files against `1ac434d`. Fixed long renderer/fixture functions and a Clippy formatting issue. Existing decision machines and effects remain authoritative. Coordinator approved Timeline-only park controls in `backlog.rs` and opt-in general `Tool::tip_at` in `kit.rs`. Preserved integrated badge, larger glyph and accessibility checks. No protected files, lint waivers or open findings.

## Spec

Fixed: initial measuring test reproduced the overlay at 520. Keyboard tips initially wrapped over the chart; tips are now placed beside the actions and keyed per button. Corrected two clipped edge pixels on the epic number. Updated the older split-pane assertion that required actions below the title. Hover/Tab bounds, tooltip names, rendered ellipsis, Copy/Copied, note, optional park flow, stale confirmation and reason, refusal, checkout routing and Undo verified. No open requirements found.

## Risk

Important regression fixed: the first workspace run caught Copy taking Backlog's first Tab stop (`wake::backlog::unreachable`). `number.rs` restores secondary tab grouping. That test and Board keyboard copy now both pass. Graph receipt retry, expiry and scope pass `graph_batch` and `epic_map`; Timeline write and exact restoration pass `triage`. Rail sheet bounds and activation pass. Evidence level 4: automated GPUI input with scratch repositories, including failures and retry. No changes to storage, wire, public APIs or shared config. The copy feedback timer is local to the mounted control. No outstanding Critical or Important findings.

## Verification

`CARGO_BUILD_JOBS=2 RUST_TEST_THREADS=2 nice -n 19 scripts/gate.sh` exited **0** on `d6bb86c`. Log `.pi/triage/gate-242.log` in the build worktree. Final output excerpts:

```text
test result: ok. 536 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out
advisories ok, bans ok, licenses ok, sources ok
lint floor ok (68 entries, 6 crates)
crates/docket-platform/tests/boundary.rs: OK
text guard ok (914 tests, 0 expectations)
Ran 10 tests in 0.267s
OK
```

`git diff --check` clean. Main checkout `docket check`: valid, no errors; unrelated ticket age and claimed-work warnings. No scratch terminals or desktop windows started.

## Not verified

No live desktop, external screen reader or non-Linux run. Declined to assess unrelated integration features independently of the workspace gate. The latest fetched integration tip was #242; later merges require recapture if they change the window. Remaining work: coordinator publication and owner trial.

## Try it

In the coordinator-installed build, open Tickets → Timeline. Hover a long row, then Tab through check, stack, cross and Copy number. The row stays still, the title ends in dots, and every day remains visible. Hover the stack to read Move to Backlog. On a disposable ticket, enter a reason, Park, then Undo in that row. The cross must ask for confirmation before closing. In Board, Work approvals or Backlog, hover a parent line and copy its number; the check briefly replaces the copy glyph without opening the ticket.

Offscreen replay from the build worktree: `DOCKET_TRIAGE_SHOTS=$(mktemp -d) CARGO_BUILD_JOBS=2 RUST_TEST_THREADS=2 nice -n 19 cargo test -p docket-window --locked triage_column_captures` (one passed). The test seeds temporary tickets itself. Native GPUI; no browser preview unit, URL, database, walkthrough or recording applies.
