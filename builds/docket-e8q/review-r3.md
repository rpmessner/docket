# Review: docket-e8q round 3

Coordinator t5cg, 2026-12-21. Report: `builds/docket-e8q/report-r3.md`, head `22a33d9dfe59f10d644f1dc1b60de91bcacea443`.

Accepted.
- **The fix:** after Hide and unhide, Minimize and Close Window fall back from the active window to the frontmost docket window, then to the only window.
- **The test:** a regression test with no active window failed before the fix ("Close Window left the window open") and passes now. The menu and shortcut tests pass, and the gate passed at the head.
- **Unchanged:** the approved menu contents and shortcuts, Linux, the lint exception (one, already approved) and the capture helpers.

Open before publishing:
- A Mac check at this head by the work_mac checks session: `scripts/mac/check.sh --full`, the Hide-then-unhide case, and the menu captures. The branch was pushed at 22a33d9d and the request sent.
- After publishing, an owner step to press the eight shortcuts by hand: ⌘H, ⌘Q, ⌘X, ⌘C, ⌘V, ⌘A, ⌘M, ⌘W.
