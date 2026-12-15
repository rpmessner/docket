---
id: docket-s2j
title: "Build limit control: the number flickers back and forth after clicking − or +"
type: bug
status: closed
priority: 2
parent: null
blocked_by: []
related: ["docket-0dt"]
supersedes: []
discovered_from: null
labels: []
created: 2026-12-14
closed: 2026-12-14
close_reason: "A successful limit save now discards reads that started before it, and each click adjusts the current limit instead of the value drawn at render time; both failures reproduced in input tests first; gate exits 0. Open: not tried in the real window."
---

## Owner report, 2026-12-14
Setting the build limit in the window works, but "using the - + buttons makes a weird flash where the number can go back & forth after you click it".

## Likely shape (not diagnosed)
The control shows the clicked value, then a refresh from disk shows the old value before the write lands, then the new one again. Reproduce in a rendered test before fixing.

## Acceptance
- [ ] After a click the number changes once and never shows an older value
- [ ] Fast repeated clicks end on the last value clicked

## Notes
- 2026-12-14 docket: Backlog: Deferred by request
