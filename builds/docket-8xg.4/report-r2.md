# Triage drag and epic tickets

Built option A on `feat/docket-8xg.4-triage-drag` (`b588f5a3`). Drag cards between lanes or reorder First. Dropping into Paused opens the existing review; nothing changes until you confirm. An epic’s ticket list opens inside the card and scrolls at 245 px. First, Pause, Undo, and the ⋯ menu use the existing controls and records. Paused cards keep their existing sort order.

Captured: 2c75c5596fc3316f42a0c88a9076097457874d25 b588f5a3a1ee6c448a6cbda32871b0578cdb26bb

[Five before/after pairs](evidence/manifest.json), at 1600 × 1000 in private Sway, using normal dev binaries, the same light theme and fictional Harbor/Beacon tickets, an isolated Herdr, and a stub forge. Extra captures: [Escape](evidence/extra/triage-drag-escaped.png), [one project](evidence/extra/triage-one-project-review.png), and [24 tickets at 760 px](evidence/extra/triage-narrow-long-epic.png).

**Verified:** The Rust gate and `docket check` passed. In the live fixture I reordered First both ways, cancelled with Escape, forced a real permission-denied write, retried, and undid it. With one project I confirmed a drop into Paused, dragged back to First, undid the move, then resumed by dragging to In turn. Tab and Space reached and moved the sixth ticket in the long epic at 760 px. The scheduler granted only `harbor-3.1`; its siblings and epic stayed paused. No build was launched. Private processes are closed; macOS UI was not tested.

**Try:** In Triage, drag the ferry landing between the two First cards, then try dropping it into Paused and cancel the review. Open the boathouse’s **3 tickets** and choose **Do first** for the roof. The roof should appear in First while the boathouse and the other two tickets stay paused. The isolated Linux fixture can be restarted with `python3 /var/tmp/docket-8xg4-build/capture.py start` and `python3 /var/tmp/docket-8xg4-build/capture.py open after`; use `capture.py close` when finished.
