# docket-ghb — integration round 3

`feat/docket-ghb-owner-steps` is clean at `d21a369`. `scripts/gate.sh` exited 0. No push or PR.

- `e6bb14adb17bb5b3a62bc6a7bd758cb4c1e5f294` completed the in-progress merge of `8a98a5f`. In `args.rs`, kept the `question new --pull` refusal and the explicit owner flag requirement for steps. In `go/view.rs`, kept selectable reasons and the View step link. The configured-repo resolver still gates delivery.
- `d21a3691089d7c3faa944e19fef9a3735ffa2173` uses the shared text element and a Steps selection pane with its own scroll handle. Select instructions, Then lines, commands and history, including the muted Cannot do reason. Button labels are outside the selection. README and spec updated.

## Renders

Recaptured all eight offscreen and compared them at logical size. List, reason editor and empty were pixel-identical at both widths. Replaced and inspected the two changed captures: [done, 658](steps-final-done-658.png) and [done, 1198](steps-final-done-1198.png). The reason follows the instruction inline at 658. In the narrower right pane at 1198 it wraps below the instruction rather than disappearing under an ellipsis.

## Verification

The new rendered test first failed on nonselectable text, then caught GPUI firing Done after a drag inside the button. Done and Send reason now require a click within the shared 4px threshold, including intermediate movement. Tests cover copying across the three request blocks and across the history title and reason, dragging from text onto Done, within Done, away and back, and within Send reason. Records stay open on those drags. Normal clicks still publish.

`tests::pull_approval_requests_belong_on_the_pull_requests_tab`, `tests::unconfigured_repo_keeps_outcome_without_pasting` and all four `input_tests::wake::steps` tests passed. 199 window tests passed, 0 failed. `docket check` valid, unchanged stale Go warning for closed docket-b1n. No native scratch windows opened; only docket PID 1977368 with ordinary runtime `/run/user/1000` at handoff. Clipboard and pointer checks used headless GPUI, not the owner's session.

```text
text guard ok (340 tests, 0 expectations)
..........
----------------------------------------------------------------------
Ran 10 tests in 0.267s

OK
```
