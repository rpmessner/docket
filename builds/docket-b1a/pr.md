## Summary

An epic whose work is all closed now shows as Finished and offers one button to close it. Before, such an epic looked like any other open epic (the Navigation epic sat that way with every child closed), and the progress bar was a full-width stripe whatever the progress.

```text
open epic, has children, every descendant closed
  Board / Graph tile     "Finished · N closed"   [ Close epic ]
  Go tab                 "<id> · <title>  Finished · N closed"   [ Close epic ]
  Close epic -> confirm -> rechecks the tree under the write lock -> closed, with Undo
  docket check           warns: finished epic still open
  docket close <last child>   prints a notice naming the parent

Board progress bar       fill = closed / total   (0, half, full measured as 0 / 80 / 160 px)
```

- Undo reopens the epic but never restores approval that was revoked: without inherited Go it returns to Backlog.
- New work arriving during the confirmation refuses the close.
- A finished sub-epic no longer counts in Ready or Go.
- Go tab order: New, needs your decision; Finished epics; Ready; Stalled; Approved. A finished epic is not counted in the badge; a Backlog epic whose children are all closed is a new decision, not Finished.
- Nothing closes by itself and agents get no new command; the coordinator close-out doc now says to check the parent.
- README and spec updated.

## Try it

After the coordinator installs this: when the last ticket of an epic closes, the epic's tile on Board and Graph reads "Finished · N closed" with Close epic, and the Go tab lists it. Press Close epic, confirm, and it moves to Done; Undo brings it back.

## Evidence

- **Before:** the core table had no finished state for a sub-epic; closing a last child printed nothing; none of six rendered surfaces offered the action.
  **After:** all pass, including confirm and cancel, close and Undo across a reload, and refusal when new work arrives during confirmation.
- Gate: `scripts/gate.sh` exits 0 on this branch, which contains the integration tip (re-run by the coordinator).

Made-up data, offscreen captures:

| Before | After |
| --- | --- |
| ![before](https://github.com/rpmessner/docket/blob/79255995ddff1e3ef06b5191040debf741b5983b/docket-b1a/before-1198-Go.png?raw=true) | ![after](https://github.com/rpmessner/docket/blob/a63280bdfa55056702c9049086238cc00b393474/docket-b1a/r2-1198-Go.png?raw=true) Graph tile and Go tab: Finished · 2 closed, Close epic |
| ![before](https://github.com/rpmessner/docket/blob/79255995ddff1e3ef06b5191040debf741b5983b/docket-b1a/before-658-Board.png?raw=true) | ![after](https://github.com/rpmessner/docket/blob/a63280bdfa55056702c9049086238cc00b393474/docket-b1a/r2-658-Board.png?raw=true) narrow Board |
| ![before](https://github.com/rpmessner/docket/blob/79255995ddff1e3ef06b5191040debf741b5983b/docket-b1a/before-1198-board-1.png?raw=true) full stripe at half done | ![after](https://github.com/rpmessner/docket/blob/a63280bdfa55056702c9049086238cc00b393474/docket-b1a/r2-1198-board-1.png?raw=true) bar half filled |
| new | ![mixed](https://github.com/rpmessner/docket/blob/a63280bdfa55056702c9049086238cc00b393474/docket-b1a/r2-1198-mixed-Go.png?raw=true) with docket-s2p merged in: New, needs your decision; then Finished epics; then Ready |

**Not verified:**
- Not tried on the owner's real window or tickets.
- In the mixed capture an epic tile reads "1/1 done" above "Done 0", and closed tickets without an epic appear as a "No project" tile under Finished. Both look wrong and are not fixed here.
- "Finished · 2 closed" is drawn in the link colour although only the tile is clickable; left for the wording and colour pass in docket-akf.

## Merge Danger

**Door:** two-way

**Blast Radius:** small

`docket check` gains a warning in every repo that has a finished epic left open; it is a warning, not an error. Closing an epic is undoable.

🤖 Generated with [Claude Code](https://claude.com/claude-code)
