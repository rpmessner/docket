---
id: docket-xg4.2
title: "Scrolled content is hidden under fixed bars"
type: bug
status: closed
priority: 1
parent: docket-xg4
blocked_by: []
related: []
supersedes: []
discovered_from: null
labels: []
created: 2026-12-17
closed: 2026-12-17
close_reason: "Merged as pull request 338."
---

## For you
Scrolling panes run under the fixed bars at their bottom edge: the document drawer cuts a line of brief.md in half behind its back/close bar (capture 11), and the ticket reader hides the last document link (report.md) under its action footer, leaving only a few pixels (capture 10). Give each scroll area bottom padding so its last line scrolls fully into view above the bar. Neon critique F4, F7 in notes/2026-12-17-audit-neon-design-critique.md.

## How to check
Open docket-2ht.3 and its brief.md, scroll to the end of each: the last document link and the last line of the brief are fully visible above the bar.

## Visual change
No

## Notes
- 2026-12-17 user: Coordinator reviewed report.md: fix verified (red at base, green at 21f951b2, gate passed), captures checked. Discovered items already ticketed: stale Decisions tab in the drawer is docket-xg4.4; the scroll cue is docket-xg4.5. Publishing.
