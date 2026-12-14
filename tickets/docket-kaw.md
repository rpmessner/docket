---
id: docket-kaw
title: "A build that carries two tickets shows the second as unclaimed"
type: bug
status: closed
priority: 3
parent: null
blocked_by: []
related: []
supersedes: []
discovered_from: null
labels: []
created: 2026-12-13
closed: 2026-12-13
close_reason: "A ticket label may list several ids (ticket=a,b); each counts as building in pickup, check, the Board and Go; a session counts once against limits; probe and tests pass."
---

From the skills coordinator 2026-12-13. A Herdr terminal has one ticket label, so a build briefed with two tickets leaves the second as 'claimed, nothing running' in check and 'unclaimed' in pickup until the coordinator holds it by hand. This coordinator hit the same with dot-o0t and dot-509.

## Acceptance
- [ ] Pickup and check treat every id in a comma-separated ticket label (ticket=a,b), or a second label (decide with what hc allows), as building.
- [ ] dispatch's launch line documents it (skills side, separate ticket there).
