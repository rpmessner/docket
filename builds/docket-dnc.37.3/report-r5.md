# docket-dnc.37.3 round 5 — Timeline triage and tab rows

Merged `origin/main` (`81bc04c72c70f03fcf9d7b3cdc6f567b424d3838`, PR 71) into `feat/docket-dnc.37.3-split-desk` at `37b9d9b90bfb7c597d23d7ce39547bb0b96d8ca1`. Both commits passed hooks. Clean worktree, no push.

- `c170867479837df794339e0fc46a48cd1dcd7d04` — merge. `lib.rs` checks the round 4 window-wide write timestamp, triage timestamp and batch timestamp before installing a refresh. `timeline/view.rs` uses `ticket_width()` for the 880 px breakpoint, axis and legend. Kept the row target and upstream triage controls, not the old drawer subtraction. Hidden Timeline no longer claims keyboard focus.
- `c04e0a748e4009a1921957b97442ab5507090b07` — removed both static group headings and the 340 px exception. Split rows contain only controls; narrow mode retains the real Tickets / Decisions switch. Updated README.

## Try it

Run `target/debug/docket ui`. On Timeline, click a title to read on the right. Hover another row and choose **Close as stale**, then **Cancel**: the controls change in that row while the same ticket remains open. In a scratch repo, **Still wanted** gives an inline Undo. Switch to a different checkout and back: Undo belongs only to its originating checkout. PR 71 already keys receipts and asynchronous completions by checkout path then ticket ID, so there is no second copy in `RepoView`.

## Verification

Three incoming tests clicked the old bottom navigation and stayed on Dashboard. Replaced fixed coordinates with rendered row/button targets. The tests check that actions do not change ticket selection, refusal can be dismissed, close requires confirmation, and undo restores files. Added `triage_stays_in_its_checkout_and_leaves_the_reader_alone` with identical ticket IDs in two checkouts at 548, 1198 and 1400 logical pixels. Existing row-click and keyboard tests pass.

- `cargo test -p docket-window --locked`: 136 passed. `cargo test -p docket-cli --locked --test write triage`: 3 passed.
- `scripts/gate.sh` exit 0 (`target/r5-gate`), no warnings. `docket check` valid, `git diff --check 37b9d9b..HEAD` clean.

```text
advisories ok, bans ok, licenses ok, sources ok
lint floor ok (68 entries, 6 crates)
test tests::platform_names_stay_in_platform ... ok
text guard ok (260 tests, 0 expectations)
Ran 10 tests in 0.266s
OK
```

## Captures

[1198 × 689 default](evidence/r5-owner-timeline.png) · [ticket open](evidence/r5-owner-ticket.png) · [smallest fixed split](evidence/r5-split-small.png) · [548 px narrow toggle](evidence/r5-min-timeline.png)

| Logical window width | Buttons | Confirmation | Refusal and receipt |
| --- | --- | --- | --- |
| 548 | [buttons](evidence/r5-548-buttons.png) | [confirm](evidence/r5-548-confirm.png) | [result](evidence/r5-548-receipts.png) |
| 1198 | [buttons](evidence/r5-1198-buttons.png) | [confirm](evidence/r5-1198-confirm.png) | [result](evidence/r5-1198-receipts.png) |
| 1400 | [buttons](evidence/r5-1400-buttons.png) | [confirm](evidence/r5-1400-confirm.png) | [result](evidence/r5-1400-receipts.png) |

This branch has no draggable divider. Tested the exact 548 px Timeline width in single-pane mode, plus 559 px at the smallest fixed split, about 779 px at the default split and 910 px for the wide Triage column. At compact widths the controls fit below the date markers opposite Idle / Age. No overlap or label clipping seen. The refusal and saved note stay inside separate rows. The tab labels and counts fit without the headings.

The first four captures are from the scratch desktop window on silent workspace 15. The table uses GPUI fixture windows at 2× scale after rendered input; temporary capture code removed before the gate. Only scratch files changed. PID 3186949 closed. Final Hyprland check found only unrelated PID 3168237 with `/run/user/1000`.
