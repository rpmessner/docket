---
id: docket-q9m.5
title: "docket slot check: find, carry over and redeem a build's grant in one command"
type: task
status: closed
priority: 2
parent: docket-q9m
blocked_by: ["docket-nwi.22","docket-p9m.19.5","fm-0v5.13"]
related: []
supersedes: []
discovered_from: null
labels: []
created: 2026-12-26
closed: 2026-12-29
close_reason: "Not needed: it moved logic out of go-state.py, launch.py or closeout.py, which are deleted; owner accepted closing these leftovers (sk-q-c1de45b49169500b, instruction e68ad1cbaefa on docket-q9m)"
---

## For you
A launch asks docket once whether a ticket's job may start, and docket finds, carries over and redeems the grant itself.

## Why now
Row 3 of sk-hcd. launch.py does this in about 400 lines (`grant_for`, `require_grant`, `inherited_finishing_grant`, `redeem_slot`, `check_launching`, `release_slot`, around lines 1614-1954) on top of `docket slot` and `docket capacity`. After the slot live week (docket-nwi.22) and the collision pilot (docket-p9m.19.5), which measure this path. Each move runs as one chain: docket ships the command, dotfiles' guards accept both forms, foreman and skills switch their callers and leave a forwarding script with the same output, dotfiles drops the old name, and skills deletes the forwarder.

## Touches
- `docket slot check <ticket> --job <job>`: the grant rule, the finishing-grant carry-over and redeem, with launch.py's refusals

## Leaves alone
- Ranking and capacity (docket-nwi)
- Collision admission (docket-p9m.19)

## How to check
Tests: each launch.py refusal and grant case gives the same answer; `verify-slots` and `verify-collisions` pass.

## Risk or cost
Medium: this is the launch path for every build.

## Visual change
No

## Notes
- 2026-12-26 docket: Backlog: Created without an approved epic
- 2026-12-26 user: Dotfiles (dot-uef) takes exact verb names from 'docket contract --json': this ticket also lists its command, flags and new JSON fields there. Done when includes the contract entry.
- 2026-12-26 docket: Backlog: Deferred by request
- 2026-12-26 user: Paused by the owner (docket-q-17473c1bcaec1cde, instruction 9a42ce367b83): back to its current approval when fm-0v5.13 closes; the foreman coordinator will say so.
