---
id: docket-q9m
title: "Docket commands for dispatch's record code"
type: epic
status: open
priority: 2
parent: null
blocked_by: []
related: []
supersedes: []
discovered_from: null
labels: []
created: 2026-12-26
closed: null
close_reason: null
---

## For you
Dispatch's scripts stop keeping their own rules about docket records. Docket gives each one a command, and the skills scripts that did the work by hand go away.

## Why now
The accepted audit sk-gmv.2 found code in the skills dispatch scripts that reads and writes docket records. Many of the bug fixes in skills since 2026-12-13 were in that code. The owner set the order in sk-q-900b8a85d5d85961. The plan and four coordinator reviews are on sk-hcd. Each move runs as one chain: docket ships the command, dotfiles' guards accept both forms, foreman and skills switch their callers and leave a forwarding script with the same output, dotfiles drops the old name, and skills deletes the forwarder.

## Touches
- `docket question new` and `docket step create` (reuse and lock)
- `docket instruction` (ordinary instructions)
- `docket ready --go --json` and `docket stalled`
- `docket slot`
- A new `docket records plan` read

## Leaves alone
- Herdr glue, the gate runner, coordinator-start, git push and opening pull requests: these stay in skills
- Parsing dispatch build reports (file-design-question.py)
- The /tmp space check
- The switch and delete tickets in skills, foreman and dotfiles, which are blocked by these

## How to check
Each child is closed with its command shipped, and the skills ticket that switches callers is unblocked.

## Risk or cost
Each child adds a command that nothing calls until skills switches. The risk sits in the switches, which keep a forwarding script for one release.

## Visual change
No

## Notes
- 2026-12-26 docket: Backlog: Created without an approved epic
