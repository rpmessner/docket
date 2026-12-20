---
id: docket-m5x
title: "Drop docket's foreman fallbacks: old lock, registry and actor names"
type: task
status: open
priority: 2
parent: null
blocked_by: ["docket-to0","sk-k6c"]
related: []
supersedes: []
discovered_from: null
labels: []
created: 2026-12-19
closed: null
close_reason: null
stage: "build"
---

## For you
docket stops reading or taking anything with foreman's name once foreman is retired everywhere.

## Why now
docket-to0 added fallbacks so docket keeps working beside foreman: it also takes .foreman-write-lock, reads ~/.config/foreman when docket's registry is missing, and reads FOREMAN_ACTOR. They should go when no repo uses foreman any more (skills sk-k6c retires it).

## Touches
docket's write lock (drop the second lock), legacy_registry_dir and its notice, the FOREMAN_ACTOR fallback.

## Leaves alone
docket's own registry, lock and DOCKET_ACTOR.

## How to check
With foreman's folder present but no docket registry, docket reports a missing registry instead of reading foreman's. A write takes only .docket-write-lock. FOREMAN_ACTOR is ignored.

## Risk or cost
Breaks any machine still relying on foreman's files; do it only after every machine has docket's registry.

## Visual change
No

## Notes
- 2026-12-19 docket: Backlog: Created without an approved epic
- 2026-12-19 user: Before merge: confirm docket's own registry exists on this machine and on work_mac (ask the work_mac docket session for a read-only check), since this removes the fallback to foreman's registry.
