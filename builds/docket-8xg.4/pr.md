## Summary

Triage gets dragging, and an epic opens to its tickets inside its card (your pick A: tickets inside the card).

```text
Triage
  drag          carry a card between First, In turn and Paused, or up and down First; a line marks where it lands
  Escape        cancels a drag
  drop on Paused   opens the same review as Pause; nothing changes until you confirm
  failed save   the card goes back where it was; the strip says so, with Try again
  epic card     [3 tickets] opens its tickets inside the card (scrolls past 245 px)
                each ticket: Do first · Pause · Not first, acting on that ticket only
```

Tickets: docket-8xg.4
Design: docket-8xg.4 docket-q-9590b87cf3e58aad ab9ae2d8e1affc24c9382a26f12235cda1416e67e5565ecc574093226dc712e6 A: tickets inside the card
Visual change: docket-8xg.4/drag: a carried card follows the pointer, and a line between First cards marks where it lands
Visual change: docket-8xg.4/drop-refused: a move that can't be saved puts the card back and the strip says why, with Try again
Visual change: docket-8xg.4/pause-review: dropping on Paused opens the same question as Pause
Visual change: docket-8xg.4/epic-first: one ticket of a paused epic goes first while the epic and its other tickets stay paused
Visual change: docket-8xg.4/epic-child-pause: one ticket pauses while its epic and the other tickets stay in turn

## Try it

After install, open Triage. Drag the ferry landing between the two First cards, then drop it on Paused and cancel the review. Open the boathouse's **3 tickets** and choose **Do first** for the roof: the roof appears in First while the boathouse and its other two tickets stay paused. Press Escape mid-drag to cancel.

## Evidence

Captured: 2c75c5596fc3316f42a0c88a9076097457874d25 b588f5a3a1ee6c448a6cbda32871b0578cdb26bb

Both sides come from regular builds in a private Sway session at 1600 × 1000, light theme, with made-up Harbor and Beacon tickets, isolated Herdr and a stub forge. Main has no dragging or ticket list, so the before pictures show the same moment with today's buttons.

| Change | Before | After |
| --- | --- | --- |
| docket-8xg.4/drag | ![before](https://github.com/rpmessner/docket/blob/87680bb6b3f00d983e1e27e4ce3ab81d2eb4b923/docket-8xg.4/drag/build-before.png?raw=true) | ![after](https://github.com/rpmessner/docket/blob/87680bb6b3f00d983e1e27e4ce3ab81d2eb4b923/docket-8xg.4/drag/build-after.png?raw=true) |
| docket-8xg.4/drop-refused | ![before](https://github.com/rpmessner/docket/blob/87680bb6b3f00d983e1e27e4ce3ab81d2eb4b923/docket-8xg.4/drop-refused/build-before.png?raw=true) | ![after](https://github.com/rpmessner/docket/blob/87680bb6b3f00d983e1e27e4ce3ab81d2eb4b923/docket-8xg.4/drop-refused/build-after.png?raw=true) |
| docket-8xg.4/pause-review | ![before](https://github.com/rpmessner/docket/blob/87680bb6b3f00d983e1e27e4ce3ab81d2eb4b923/docket-8xg.4/pause-review/build-before.png?raw=true) | ![after](https://github.com/rpmessner/docket/blob/87680bb6b3f00d983e1e27e4ce3ab81d2eb4b923/docket-8xg.4/pause-review/build-after.png?raw=true) |
| docket-8xg.4/epic-first | ![before](https://github.com/rpmessner/docket/blob/87680bb6b3f00d983e1e27e4ce3ab81d2eb4b923/docket-8xg.4/epic-first/build-before.png?raw=true) | ![after](https://github.com/rpmessner/docket/blob/87680bb6b3f00d983e1e27e4ce3ab81d2eb4b923/docket-8xg.4/epic-first/build-after.png?raw=true) |
| docket-8xg.4/epic-child-pause | ![before](https://github.com/rpmessner/docket/blob/87680bb6b3f00d983e1e27e4ce3ab81d2eb4b923/docket-8xg.4/epic-child-pause/build-before.png?raw=true) | ![after](https://github.com/rpmessner/docket/blob/87680bb6b3f00d983e1e27e4ce3ab81d2eb4b923/docket-8xg.4/epic-child-pause/build-after.png?raw=true) |

Other states, after: Escape mid-drag ![after](https://github.com/rpmessner/docket/blob/87680bb6b3f00d983e1e27e4ce3ab81d2eb4b923/docket-8xg.4/extras/build-triage-drag-escaped.png?raw=true), one project ![after](https://github.com/rpmessner/docket/blob/87680bb6b3f00d983e1e27e4ce3ab81d2eb4b923/docket-8xg.4/extras/build-triage-one-project-review.png?raw=true), a 24-ticket epic at 760 px ![after](https://github.com/rpmessner/docket/blob/87680bb6b3f00d983e1e27e4ce3ab81d2eb4b923/docket-8xg.4/extras/build-triage-narrow-long-epic.png?raw=true)

- In the private session: First reordered both ways; Escape cancelled; a forced permission-denied write put the card back, then Try again and Undo worked. In one project, a drop on Paused was confirmed, dragged back to First, undone, then resumed by dragging to In turn.
- Tab and Space reached and moved the sixth ticket in a long epic at 760 px.
- The scheduler granted only the ticket put first; its epic and siblings stayed paused. No build was launched.
- `nice -n 19 env CARGO_BUILD_JOBS=3 RUST_TEST_THREADS=3 scripts/gate.sh` exited 0 on the final commit, and `docket check` passed.

## Merge Danger

**Door:** two-way

**Blast Radius:** window

Dragging reuses the existing First, Pause and Undo records; nothing new is stored. docket-8xg.5 (Triage on another machine's tab) shares the Triage model and may need a merge after this.

🤖 Generated with [Claude Code](https://claude.com/claude-code)
