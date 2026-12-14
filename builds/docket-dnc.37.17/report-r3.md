# docket-dnc.37.17 · Integration

Merge `f1f0eef30f73bae5feea3bede59ca84d26ed51e2` on `feat/docket-dnc.37.17-answered-history` joins `985b492` and split desk `8a98a5f`. Worktree clean. No push or PR.

The conflict in `questions/cards.rs` kept the incoming deferred engagement handler and the shared card's crate visibility. Answered uses that card for detail. The date, kind, title, answer and ticket/PR in each row use the same selectable text element as List, with separate selection and scroll targets for the two virtual lists. Dragging in the opened question scrolls the detail, not the waiting queue.

**Verified:** `input_tests::selection::answered_row_drag_copies_without_opening_and_click_opens_selectable_card` failed before wiring the row (`missing Yes`). It now copies the reply by dragging without opening a row or adding a visit, opens the row on a click at the same point, and copies question text without adding a visit. Change answer stays available.

- Seven focused Answered tests passed with `DOCKET_ANSWER_SHOTS` pointing at the scratch Atlas fixture. Regenerated all ten `ans-final-*.png` captures at 658 and 1198. ImageMagick found zero differing pixels for each; `cmp` confirmed all ten are byte-identical to the files beside this report. No replacements needed.
- `scripts/gate.sh` exited 0, including 202 window tests. Isolated XDG directories and recording hc stub. No scratch windows remain.
- `git diff HEAD^2 HEAD --check` clean. `docket check` valid, existing stale Go mark warning on docket-b1n.

Gate tail:

```text
text guard ok (338 tests, 0 expectations)
..........
----------------------------------------------------------------------
Ran 10 tests in 0.261s

OK
```
