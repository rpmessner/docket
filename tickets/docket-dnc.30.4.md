---
id: docket-dnc.30.4
title: "A limit on running builds, set by Ryan"
type: task
status: closed
priority: 2
parent: docket-dnc.30
blocked_by: ["docket-dnc.30.1"]
related: []
supersedes: []
discovered_from: null
labels: []
created: 2026-12-13
closed: 2026-12-13
close_reason: "Merged in pull request 54; Ryan's try of the Builds control still invited."
---

## What to build
A setting for how many builds may run at once and per repo, read by the coordinator before it starts go work; shown in the window with the current count of running builds (read from Herdr labels).

## Acceptance
- [ ] The limit lives in docket config; the coordinator's dispatch step reads it
- [ ] The window shows running n of limit
- [ ] With the limit reached, go tickets wait and the window says why
