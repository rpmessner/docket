---
id: docket-dnc.37.19
title: "Decisions tabs change size abruptly when the pane gets narrow"
type: bug
status: closed
priority: 2
parent: docket-dnc.37
blocked_by: []
related: []
supersedes: []
discovered_from: null
labels: []
created: 2026-12-13
closed: 2026-12-13
close_reason: "Owner picked a scrolling tab strip; one text size and height at every width, whole tabs only, edge controls carry hidden pending counts; rendered tests and gate pass."
---

Owner, 2026-12-13, with a capture of the narrow tab row: 'odd behavior when the tabs pane crosses a width threshold, not a big fan'.

Cause: below 490 px of Decisions pane width the tab row switches to a compact form in one step: 12 px text, no padding or gap, labels spread edge to edge, smaller count dots. Dragging the divider across that width makes the whole row jump.

## Acceptance
- [ ] Tab text is one size at every pane width; nothing in the row changes size at a threshold.
- [ ] When five tabs do not fit, the row degrades in a way that does not move or resize the tabs that still fit. Render at least three candidates at 300 (the divider minimum), 420, 489, 491 and 658 px of pane width and run ux-critique: (a) the row scrolls sideways, active tab kept in view, a fade at the cut edge; (b) trailing tabs collapse into a 'More' menu that carries their counts; (c) shorter labels at all widths so no switch is needed. The owner picks from the captures: stop and report before finishing the implementation.
- [ ] Counts stay visible for every tab that is visible, and a count hidden behind 'More' shows on it.
- [ ] Keyboard and click behaviour unchanged; rendered tests drag the divider across the old threshold and assert no size change.
