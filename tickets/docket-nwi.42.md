---
id: docket-nwi.42
title: "Loop record paths that start with ~/ are expanded when docket reads them"
type: bug
status: closed
priority: 1
parent: docket-nwi
blocked_by: []
related: []
supersedes: []
discovered_from: null
labels: []
created: 2026-12-21
closed: 2026-12-22
close_reason: "Merged as pull request 508: builds recorded with ~/ paths in their loop records now get their notices and collision claims, since docket expands the home path when it reads them."
stage: "end"
---

## For you
A build whose record gives its folders as `~/...` is still found by docket: its coordinator gets its notices and its files count for collisions, the same as with a full path.

## Why now
Asked by the skills coordinator: its change sk-cez (skills pull request 256) makes dispatch write home-relative paths in `loop.md` (Worktree, Report, Brief, Reviewed lines, the runner's result path), and is held on this. Some records already carry `~/` by hand (skills `builds/sk-6us/loop.md`). Docket reads Worktree literally, so a `~/` value matches nothing, silently. Detail: skills repo, `builds/sk-cez/review-r3.md`.

## Touches
Reading path fields of `loop.md` in `crates/docket-core/src/doc/loop_record.rs`: a leading `~/` is expanded to the reader's home folder. Callers: `launcher()` (compared with a terminal's folder; used by `coordinator/notices.rs` to find a build's coordinator) and `build_checkout()` (feeds `slots/collision/git.rs`, compared with the tree root).

## Leaves alone
What dispatch writes; any path that does not start with `~/`; `~user/` forms.

## How to check
Tests: `launcher()` finds the coordinator for a record whose Worktree is `~/x` when the terminal's folder is the full path; the collision match holds for a `~/` record; a full-path record behaves as before; with no home folder known the value is left as written and matches nothing, without a panic.

## Risk or cost
Small.

## Visual change
No
