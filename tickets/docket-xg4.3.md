---
id: docket-xg4.3
title: "\"0 waiting\" on Pull requests uses the attention colour"
type: bug
status: closed
priority: 2
parent: docket-xg4
blocked_by: []
related: []
supersedes: []
discovered_from: null
labels: ["design"]
created: 2026-12-17
closed: 2026-12-17
close_reason: "Merged as pull request 349."
---

## For you
The Pull requests header shows "0 waiting" in the warm coral attention colour when nothing waits (captures 08, 15). Attention colour only when the count is above zero; zero reads muted. Neon critique F1 in notes/2026-12-17-audit-neon-design-critique.md.

## How to check
Pull requests with nothing waiting: "0 waiting" is muted. With one waiting, it keeps the attention colour.

## Visual change
Yes
