---
id: docket-p9m.27
title: "Record a gate result for a pull request head, so plain coordinators can merge prototyping work"
type: feature
status: closed
priority: 2
parent: docket-p9m
blocked_by: []
related: []
supersedes: []
discovered_from: null
labels: []
created: 2026-12-28
closed: 2026-12-28
close_reason: "Merged in #657: gate records without closeout.py"
---

## For you

Builds on the new route (no closeout.py) can merge in prototyping and personal projects without your Approve, as those projects' settings say, instead of waiting for an Approve the setting says isn't needed.

## Why now

`docket pull show` grants `type_prototyping`, `type_personal` and `records_only` only when gate evidence covers the pinned head, and that evidence today comes from the build's `loop.md` Stage log, which only `closeout.py publish` writes. New-route builds (skills `builds/sk-biw/coordinator.md`) run the full checks by hand and write no loop.md, so `pull show` answers `approved: false, reason: missing` (form-engine PR 91). closeout.py is being deleted (instruction 0f5d44e14c5e on docket-euh). Reported by skills t82n and form-engine t801.

## Touches

A new docket command the coordinator runs after the full checks, recording one pull request head's gate result: pass or fail, the commands run, the head commit and the time, kept in git with the ticket records. `pull show` reads it as gate evidence for that exact head, next to the loop.md reader (`Stages::gate` via `gate_requirement` in `crates/docket-core/src/pull/receipt/store.rs`). Gate carry across clean base merges works as it does for loop.md evidence.

## Leaves alone

The loop.md reader (it stays until nothing writes loop.md), Approve itself, review evidence and the project-type rules.

## How to check

- A recorded pass at the pinned head makes `pull show` grant `type_prototyping`, `type_personal` and `records_only` exactly as a loop.md gate line does. A fail, another head or no record changes nothing.
- The record can't stand in for your Approve where Approve applies, and can't cover a head other than the one named.
- CLI tests: pass, fail, wrong head, carry after a clean base merge, loop.md path unchanged. `verify-merge` comparison passes.
- Another machine reading the same git records gets the same answer.

## Risk or cost

It touches merge evidence: a wrong read could let a prototyping PR merge on a failed or stale gate. Fail closed on anything unreadable.

## Visual change

No

## Details

When it merges, tell skills (t82n) and form-engine (t801) the command so the route guide can name it.

## Notes
- 2026-12-28 docket: Backlog: Deferred by request
