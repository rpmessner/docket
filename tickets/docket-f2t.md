---
id: docket-f2t
title: "docket registry adopt: copy foreman's project registry into docket's"
type: task
status: closed
priority: 2
parent: null
blocked_by: []
related: []
supersedes: []
discovered_from: null
labels: []
created: 2026-12-19
closed: 2026-12-19
close_reason: "Merged as pull request 433."
stage: "end"
---

## For you
One docket command moves a machine off foreman's project registry: it copies foreman's projects.toml (and projects.local.toml, if present) into docket's registry folder, never overwriting, and says what it copied.

## Why now
docket-m5x removes docket's fallback to foreman's registry. work_mac has no docket registry yet (its docket session checked, read-only), so it needs a tracked one-step way to adopt foreman's before m5x merges; ad-hoc shell steps for that machine are refused by the guard.

## Touches
A new 'docket registry adopt' subcommand (or the existing registry command's equivalent) using docket's existing legacy_registry_dir and registry paths.

## Leaves alone
How docket reads its registry; foreman's files (read only, never changed).

## How to check
With foreman's registry present and docket's missing: adopt copies both files and docket then reads its own with no foreman notice. Run again: copies nothing and says so. With docket's present: never overwrites. With neither: a clear message.

## Risk or cost
Small. Must land before docket-m5x, which deletes the code it uses.

## Visual change
No

## Notes
- 2026-12-19 docket: Backlog: Created without an approved epic
