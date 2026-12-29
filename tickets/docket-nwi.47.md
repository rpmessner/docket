---
id: docket-nwi.47
title: "Consumer contract v1: list the capacity and stalled fields dispatch reads"
type: task
status: closed
priority: 1
parent: docket-nwi
blocked_by: ["docket-nwi.33","docket-nwi.41"]
related: []
supersedes: []
discovered_from: null
labels: []
created: 2026-12-22
closed: 2026-12-23
close_reason: "merged #533 as a78ace7552cc04d0065e6a2dbed4e92b826149fb"
stage: "end"
---

## For you
Dispatch can declare the docket fields it really reads and pass the consumer contract check, so a docket change that drops one of them is caught before install.

## Why now
2026-12-22, skills coordinator (sk-xr6.73): contract v1's `launcher_fields` omits fields dispatch already reads, so an honest declaration fails:
- `capacity.waiting[]`: `job`, `ticket`. go-state.py suppresses unreported reviews while a `fix_round` waits.
- `capacity.launching[]`: `ticket`, `admission.id`. launch.py checks for in-flight launches.
- `capacity.granted[].admission`: `id`, `tip`. Used for the launch admission identity and `repin`.
- `stalled.slot_waits[]`: `job`, `ticket`, added by docket-nwi.41.

sk-xr6.73 holds on this.

## Touches
`crates/docket-core/src/consumer_contract.json` (and its fixture/tests if they pin the list): add the fields above to `launcher_fields`, in the file's existing shape.

## Leaves alone
The fields themselves and their output; the guard-hook consumer; pickup values.

## How to check
The contract tests pass with the new entries. The skills declaration from sk-xr6.73 checks clean against it. Removing any of these fields from docket's output would then fail the check.

## Risk or cost
Small. A contract list change only; it waits for docket-nwi.41 to merge so `stalled.slot_waits` exists.

## Visual change
No

## Notes
- 2026-12-22 user: 2026-12-22 coordinator t5cg: docket-nwi.33 (publishing) adds fields dispatch will read once it redeems every grant: capacity.granted[].id, capacity.launching[].id, and the slot redeem reply (state, launch.ticket, launch.job, launch.id, launch.admission.tip; with --self: state, job, ticket, id). List them too, and wait on docket-nwi.33's merge as well.
- 2026-12-22 user: 2026-12-22 coordinator t5cg: docket-nwi.34 adds optional stalled fields for launcher_fields: "stalled": ["project_grant_lapses"], "stalled.project_grant_lapses": ["count", "launch_failure_reason"], "stalled.tickets[]": ["grant_lapses"], "stalled.tickets[].grant_lapses": ["count", "launch_failure_reason"]. docket-1ph.11 adds launcher.json v1 fields executable and issue_chat. The skills caller passes --reason to slot launch-failed.
- 2026-12-22 user: 2026-12-22 coordinator t5cg: docket-nwi.44 adds optional stalled stale_holds[].waits_on (date holds: until:<UTC>, with reset_at and clearable).
- 2026-12-22 user: 2026-12-22 coordinator t5cg: docket-nwi.46 adds optional capacity --json paused: [ticket ids] (owner-stopped builds holding no slot); slot journal event owner_paused.
- 2026-12-22 user: 2026-12-22 coordinator t5cg: when this merges and is installed, send the skills coordinator (t5c8) the merge commit, so it can relaunch sk-xr6.73 (dispatch's declaration). Until then every docket call warns; docket-nwi.48 makes that once a day.
- 2026-12-22 user: 2026-12-22 coordinator t5cg: docket-p9m.19.13 adds optional held_by on capacity waiting[] rows (held rows have no place or ahead) and on ready --go rows (pickup stays waiting_for_slot), plus excluded.held_by_collision. Shapes are in builds/docket-p9m.19.13/report.md under 'JSON contract for docket-nwi.47'; decide whether held_by joins launcher_fields.
- 2026-12-22 user: 2026-12-22 coordinator t5cg: owner answered docket-q-659d19e4b869019b: Additive within v1. Adding optional launcher_fields keeps v1; removing or changing one still needs a new version and snapshot. README and snapshot test change accordingly; no consumer or scripts/ change.
