---
id: docket-to0
title: "Docket stops using foreman's registry, author and lock names"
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
close_reason: "Merged as pull request 419."
stage: "end"
---

## For you
Docket stops depending on foreman's names: its project registry, author variable and write lock get docket names, and it still reads the old foreman ones during a transition, so uninstalling foreman (sk-k6c) or a runner using ~/.config/foreman can't break docket.

## Why now
Owner picked this from the foreman survey (sk-q-7e3bedf127a31a55, notes/2026-12-19-research-foreman-feature-survey.md item 1). It must land before sk-k6c in skills uninstalls foreman.

## Touches
docket-platform's registry_dir (FOREMAN_CONFIG_DIR, ~/.config/foreman/foreman.toml and foreman.local.toml), the author taken from FOREMAN_ACTOR in note writes, and the .foreman-write-lock file name; the dotfiles and skills readers of the same paths, and the Mac install script if it writes them.

## Leaves alone
Ticket files and IDs; the registry's contents and format.

## How to check
With only a docket-named registry present, the window and CLI list every project. With only the old foreman path present, they still do, and say once where to move it. The author variable and lock work under the new names, and a test covers both paths. Running docket with ~/.config/foreman removed works.

## Risk or cost
Medium: every machine's registry moves; work_mac needs the same move, done by the owner there.

## Visual change
No

## Notes
- 2026-12-19 docket: Backlog: Created without an approved epic
