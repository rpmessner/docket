# docket-4kb.20 — Kit menu

## Summary

Tickets: docket-4kb.20

Design: docket-4kb.20 docket-q-a159b36a5959df4b a142fb0885ecb9208c01442a52ff315aa084abd841f3f00fadfd28cf84805ba5 Kit menu

Visual change: docket-4kb.20/menu-658: The project menu has 32 px rows, a pin icon and a right-aligned Enter hint on the highlighted row.

Visual change: docket-4kb.20/menu-1198: The same rounded panel and pointer highlight appear in the wide window.

Branch `feat/docket-4kb.20-kit-menu`, clean at `71b5eb97ddcccd07b20bf0b6b5816c8b62ce3c68`. Fast-forwarded through #235 and #236. No push, PR, install or ticket close.

`kit::menu_panel` and `kit::menu_row` render all context menus. The existing `Kind::Menu` trigger is unchanged. The caller owns selection, shortcut text, IDs, events, width and scrolling. Lucide Pin, Pin Off and External Link join the bundled icons. The action labels, permissions, shortcuts, focus handling and dispatch are unchanged. The two original 31 px assertions in `input_tests/menu.rs` (lines 23 and 174 at base) deliberately changed to 32 px.

## Evidence

Captured: 2fd6f308348f421de606d9f0131b70f93299d91e 71b5eb97ddcccd07b20bf0b6b5816c8b62ce3c68

Whole-window GPUI shots at 1× under `/home/rpmessner/dev/utils/docket/builds/docket-4kb.20/evidence/`:

- `menu-658/{before,after}.png` — 658×876
- `menu-1198/{before,after}.png` — 1198×876

Both sides use the same temporary Atlas fixture (36 tickets, six epics, timetable project) and pointer location. Also inspected the board ticket, question evidence (documents and picture) and failing pull request menus locally. The last keeps the separator and Send back for a fix wording.

Differences from the pick: Enter is foreground #cdd6f4, not muted #9ca2bc, on #343c54 (7.56:1 instead of 4.33:1). The panel remains 216×76. The merged panel frames add rounded borders, gutters and a blue active outline around the finder. Header controls move inward 7 px and down 6 px. The menu moves from (316,36) to (310,42) at 658 and (809,36) to (802,42) at 1198. Tabs, filters and rows shift down 13 px; narrower content moves columns inward and changes title and parent ellipsis positions. Both windows are 26 px taller than the pick to retain the same final whole list row above the newly framed footer. No other menu differences observed.

## Verification and review

- Inventory: project switch/pin/unpin; pane and navigation tabs; board and list tickets and question badges; question document/picture links; step copy and preview; pull open, GitHub, screenshots, send back and resend; selected text copy. One exhaustive icon match and one row builder. The target matrix checks 32 px style and one-shot dispatch for every offered action. Existing input tests exercise the real controls.
- Red: both height checks saw 31 instead of 32; new highlight and cell probes lacked the hint and label targets. Green: 23 focused menu tests, including Shift+F10, pointer, arrows, Enter, Escape and retained focus. The measurement test uses 60- and 160-character evidence names with docket-dnc.37.17 at widths 300, 548, 658 and 1198. It checks the row, cell and hint bounds, gap and rendered trailing dots. The popup is window-relative, not clipped to a split pane.
- UX critique, colour: highlighted label 5.19:1, hint 7.56:1. No open menu contrast, token or semantic issues in the captured theme. The Enter hint also identifies the active row without colour. The initial 850 px capture clipped the bottom list row; fixed the evidence height, not the list. No brand lens (no brand guide).
- Standards: reviewed from 3bc6d6b97ec2b226d39d84adce152c8cbb89ff7c, separating the two integration merges from the eight menu files. Kept the existing state machine and kit boundary. Fixed Clippy test placement and equality assertion. No open findings.
- Spec: fixed the narrow evidence panel's margin by capping width at window width minus 16 px. End ellipsis replaces middle truncation; shortcut cannot shrink. No outstanding menu findings.
- Risk: no menu changes to persistence, wire formats, public APIs, shared config or concurrency. Graph can reuse the two crate-private kit functions; coordinate the external-link asset with viewers. No Critical or Important findings open.
- `docket check` in main: valid, no errors; unrelated docket-4bo.13 warning. `git diff --check` clean. `CARGO_BUILD_JOBS=2 RUST_TEST_THREADS=2 nice -n 19 scripts/gate.sh` exited 0. Window suite: 512 passed, 0 failed, 0 ignored. Final output:

```text
text guard ok (890 tests, 0 expectations)
..........
----------------------------------------------------------------------
Ran 10 tests in 0.283s

OK
```

## Not verified

No live desktop, alternate theme, real records or external service check. The action matrix tests dispatch, not external delivery. No scratch terminals or windows. Coordinator owns publication and installation.

## Try it

In the updated native Docket window, right-click another project. Move from Switch to Pin, then use Up and Down. The highlight and Enter hint should move together. Escape should return you to the same control without switching. Hover a tab and press Shift+F10, then Enter to open it. Right-click a question with a long filename near the edge: the panel should stay inside the window and the name should end in dots before Enter. No browser preview, URL, database, seed or recording applies.
