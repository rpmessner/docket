---
id: docket-bzn
title: "Merge verdict by project type in docket pull show"
type: task
status: closed
priority: 1
parent: null
blocked_by: ["dot-27g.2","sk-zss.1"]
related: []
supersedes: []
discovered_from: null
labels: []
created: 2026-12-19
closed: 2026-12-20
close_reason: "Merged as pull request 423."
stage: "end"
---

## For you
docket decides merges by project type: each project's type and protected paths sit in your owner-only settings (missing type = production), and `docket pull show` answers `type_personal` or `type_prototyping` when that type's conditions hold at the pinned head. Production answers stay exactly as today.

## Why now
Merge-types spec (skills sk-zss; skills docs/specs/merge-types.md decisions 5-11 and its verdict table). Blocked by skills' merge-types table and stage-log head ticket (sk-zss child 1; cross-repo, so noted rather than an edge).

## Touches
Owner project settings (type, protected_paths; agents can't write them), reading the merge-types table from skills' factory/factory.yaml on skills' default branch (cached like records_merge), the verdict as a pure function in docket-core, and `docket pull show` (new reasons; reads changed files, the body's Merge Danger door line and the build's stage log at the head).

## Leaves alone
The window (separate design ticket); the guards; owner_approved and records_only behaviour.

## How to check
The verdict function has one test per row of the spec's table plus the head-moved case. CLI tests: a personal pull request with gate and review recorded at its head answers type_personal; push another commit and it answers not approved; one touching .factory/ or marked one-way door answers not approved; a production project answers as today, byte for byte. An agent shell can't write the type settings.

Note: docket-to0 moves the same settings file out of ~/.config/foreman; whichever lands second carries the other's keys. After merge, the coordinator files the owner step to set the starting types (spec decision 7).

## Risk or cost
High: this is the merge verdict; production must not change.

## Visual change
No

## Notes
- 2026-12-19 docket: Backlog: Created without an approved epic
- 2026-12-19 user: Blocked by skills sk-zss.1 (cross-repo). Epic: skills sk-zss.
- 2026-12-19 user: Coordinator, 2026-12-19: docket-to0 (in review) moves the project registry to ~/.config/docket/projects.toml (docket's config folder, beside config.toml). Put the project type and protected_paths settings in that file, not foreman's.
- 2026-12-19 user: Coordinator, 2026-12-19: docket-p9m.8 adds Allowed::Carried / reason approval_carried. Spec decision 17 (merge-strategy): a clean tip merge must also carry merge-types' review-clean evidence across the same chain. Build that here when review-clean evidence exists, and treat a carried approval as owner Approve for protected paths and one-way doors.
- 2026-12-19 user: Coordinator: dotfiles filed dot-27g.2 (guard protects projects.toml and projects.local.toml); docket-bzn now depends on it. Small addition for you: make 'docket guard paths --json' also report the registry files as keys "projects" and "projects_local" (absolute paths, resolved like "config", XDG_CONFIG_HOME included), with a CLI test. The guard reads them from there.
