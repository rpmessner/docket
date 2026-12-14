---
id: docket-dnc.37.28
title: "Timeline rows render off: marker off its line, broken rail between rows, early title cut-off, stale actions on a 0-day ticket"
type: bug
status: closed
priority: 2
parent: docket-dnc.37
blocked_by: []
related: []
supersedes: []
discovered_from: null
labels: []
created: 2026-12-14
closed: 2026-12-14
close_reason: "Timeline rows: full-width titles, a track per row aligned with the date scale, continuous Today rail, idle and age in words; hover actions rule left as specified (open for the owner); rendered tests at 658, 830 and 1198; gate exits 0 merged with adba509"
---

## What the owner saw
Owner, 2026-12-14, screenshot of the Timeline at about 830 px pane width: "the timeline rendering looks off". Visible in it:
- The rail (vertical line) on the right is drawn per row and breaks at every row gap; in the last row (docket-lqi, 1d) the round marker sits far left of the rail, floating in the middle of the row, while the rail stays at the right edge.
- Titles are cut with an ellipsis at about 40 characters ("Window test gh_failures_are_bounded_and_red…") although most of the row is empty.
- "Idle / Age  — / 0d" reads as noise: a label with a dash for a value.
- docket-r1l, created today, Ready with Go, shows Still wanted, Backlog and Close as stale: stale actions on a ticket that is zero days old.

## What to build
Reproduce with made-up tickets of ages 0d, 1d and older at 658 and 1198. Then: one continuous rail; every marker sits on a rail at the position its date means, with a visible scale or date so the position can be read; titles use the available width; idle and age shown only when they have a value, in words; stale actions only on tickets that meet the stale rule.

## Acceptance
- [ ] Rendered tests at 658 and 1198 with mixed ages: markers on the rail, rail unbroken, titles not cut while space remains
- [ ] No stale actions on a ticket younger than the stale threshold
- [ ] Before and after captures with made-up data

## Notes
- 2026-12-14 user: 2026-12-14 coordinator: the stale-actions item was my reading of the screenshot, not the owner words. The spec mounts the three actions on every Timeline row on hover by design, so the build leaves that rule alone; the acceptance item "no stale actions under the threshold" is dropped. Whether fresh tickets should offer Close as stale is open for the owner.
