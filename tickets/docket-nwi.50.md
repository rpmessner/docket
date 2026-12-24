---
id: docket-nwi.50
title: "Gate slot wrapper tells its caller when it starts waiting and when it gets a slot"
type: feature
status: closed
priority: 2
parent: docket-nwi
blocked_by: ["docket-nwi.38"]
related: []
supersedes: []
discovered_from: null
labels: []
created: 2026-12-22
closed: 2026-12-23
close_reason: "merged #531 as 335bb3422194aaa17c3f23c63667bf210fdcea6a"
stage: "end"
---

## For you
A gate's time limit counts only once the gate has a machine slot, so a gate stuck in a long queue no longer times out without running a check. This is docket's half: the gate wrapper reports its waiting and admission to the caller.

## Why now
2026-12-22: the skills coordinator's sk-xr6.82 (dispatch's closeout.py starts the execution timeout only on admission) needs a signal from scripts/gate_slot.py. On 2026-12-21 a gate spent its whole 3,300 s queued; today's rerun of docket-nwi.38 queued for more than 34 minutes.

## Touches
scripts/gate_slot.py and scripts/test_gate_slot.py (protected: this PR is where the owner approves them). Wire shape agreed with the skills build:
- When HOUSE_GATE_ADMISSION_FD (a decimal inherited fd) is set, gate_slot.py writes 'waiting\n' just before it starts to acquire.
- Each queue message goes as 'progress <line>\n' instead of to stderr.
- Then 'acquired\n' once the lock is held and before it spawns the check.
- Each line is flushed. The fd stays out of the check subprocess.
- A failed write (the caller went away) never stops the gate; it falls back to stderr.
- Without the variable, today's behaviour is unchanged.

## Leaves alone
Admission order (docket-nwi.38's FIFO), slot count, load threshold, exit codes; scripts/gate.sh.

## How to check
- A subprocess test reads the fd and sees waiting, then progress lines while queued, then acquired before the check's first output.
- The check subprocess doesn't inherit the fd.
- Without the variable, the output is byte-identical to today.
- A closed reader doesn't fail the gate.

## Risk or cost
Low; protected files.

## Visual change
No
