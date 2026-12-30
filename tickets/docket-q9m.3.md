---
id: docket-q9m.3
title: "Go queue: hold state, finished epics, board-limit holds and research send-backs in ready --go"
type: task
status: closed
priority: 2
parent: docket-q9m
blocked_by: ["docket-n0r.10","fm-0v5.13"]
related: []
supersedes: []
discovered_from: null
labels: []
created: 2026-12-26
closed: 2026-12-29
close_reason: "Not needed: it moved logic out of go-state.py, launch.py or closeout.py, which are deleted; owner accepted closing these leftovers (sk-q-c1de45b49169500b, instruction e68ad1cbaefa on docket-q9m)"
---

## For you
`docket ready --go --json` tells a coordinator everything about the Go queue that is in docket's records, so go-state.py stops working it out.

## Why now
Row 2 of sk-hcd. go-state.py works out hold aging and clearability, finished epics, board-limit holds and research send-backs from docket's JSON (skills `dispatch/scripts/go-state.py`: `hold_state`, `finished_epics`, `board_limit_holds`, `research_send_backs`). After docket-n0r.10, because the sk-04s settings work changes the same code. Each move runs as one chain: docket ships the command, dotfiles' guards accept both forms, foreman and skills switch their callers and leave a forwarding script with the same output, dotfiles drops the old name, and skills deletes the forwarder.

## Touches
- `docket ready --go --json`: new fields for these four facts, matching go-state's output

## Leaves alone
- Pickup values that exist today
- The /tmp space check, which stays in skills
- Herdr reads (the next ticket)

## How to check
Tests: each field matches go-state.py's answer for the same fixture records.

## Risk or cost
Small; new fields only.

## Visual change
No

## Notes
- 2026-12-26 docket: Backlog: Created without an approved epic
- 2026-12-26 user: Dotfiles (dot-uef) takes exact verb names from 'docket contract --json': this ticket also lists its command, flags and new JSON fields there. Done when includes the contract entry.
- 2026-12-26 docket: Backlog: Deferred by request
- 2026-12-26 user: Paused by the owner (docket-q-17473c1bcaec1cde, instruction 9a42ce367b83): back to its current approval when fm-0v5.13 closes; the foreman coordinator will say so.
- 2026-12-26 user: [instruction b8f7f642230f] Same request as instruction 6507fb706233 on docket-q9m, which cannot be read back; act once. The owner chose "Keep them paused" (docket-q-8682af47594562ca), and docket reserves the Backlog move for the owner. Place a coordinator hold on docket-q9m.3 to .6, waiting on fm-0v5.13, with the reason "Paused by the owner until docket and dotfiles are on the runner". Leave the Go marks alone, do not make it an owner hold, and file no step or question about this. If docket refuses, keep the ticket unstarted and report it here. When fm-0v5.13 closes, check the holds have ended and release any that have not. Also repair your correction note on docket-q9m: it starts with the tag "instruction ffbdc98b3a0f" in square brackets, which instruct.py reads as a second instruction with the same id, so it refuses every read of that ticket. Keep the wording and drop the bracketed tag.
- 2026-12-26 user: [instruction 61040b54ed87] No holds are needed for the paused code moves. Owner-chat added fm-0v5.13 as a blocker on docket-q9m.3 to .6, dot-uef.1 to .4 and fm-lvf.1 to .5; the sk-ax0 tickets, sk-ax0.12 aside, and dot-uef.6 to .9 all wait on one of those. They become ready on their own after fm-0v5.13 closes, with the owner's Go still in place. Drop any plan to place or release holds on them, and keep these blockers. This replaces the hold request in b8f7f642230f; the repair of the bracketed tag in your docket-q9m note still stands.
- 2026-12-26 user: [instruction b8f7f642230f acting] hold refused (blocked, not ready); note repaired
- 2026-12-26 user: [instruction b8f7f642230f done] holds refused (hold requires a ready approved ticket; all four are blocked); replaced by 61040b54ed87; docket-q9m correction note repaired (bracketed tag removed), instruct pending reads docket-q9m again
- 2026-12-26 user: [instruction 61040b54ed87 acting] checking blockers
- 2026-12-26 user: [instruction 61040b54ed87 done] no holds placed; fm-0v5.13 blocks docket-q9m.3-.6 (checked q9m.4); Go marks untouched
