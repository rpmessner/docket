# Review: docket-cuj

Coordinator t805, 2026-12-25. `report-r2.md` (round 1 was the design round), head `71380187`. Accepted.

- Cause fixed as the ticket named: `open_running_picker` no longer fills `first`, so the menu from "Projects · N running" is the saved-order list with place numbers, arrows and type button; hidden running projects carry only the "N running" label (`Menu.running`). Panel 660 px when a running label shows.
- Matches the picked option A mockups at 1198 dark and 658 light; captures at base 951833cb (current main) and head 71380187.
- Tests cover saved order with the label in place, controls on every unparked row, renumbering on Move up, name width at both sizes, the type button, and the "+N more need you" list keeping its short form; the button and footer count tests pass unchanged.
- Known: a very long name is still shortened with "…" at about 15 letters, as in the mockup.
- Gap in my #600 review that let the bug through: I checked the button's count, not the menu it opened. Noted in coordinator notes.
- Gates: gate.sh ok at 71380187. Publish reruns it.
