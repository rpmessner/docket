---
id: docket-nwi.36
title: "An open question on a ticket waiting for its design round silently drops it from the slot line"
type: bug
status: closed
priority: 2
parent: docket-nwi
blocked_by: []
related: []
supersedes: []
discovered_from: null
labels: []
created: 2026-12-21
closed: 2026-12-23
close_reason: "merged #536 as 1670d367bb60058cdca47dccc0ab410d40e703d5"
stage: "end"
---

## For you
Asking a question on a ticket that is waiting for its design round no longer takes it out of the slot line, unless the question is the design pick itself.

## How to check
With a design ticket waiting as a design round: file a `--kind choice` or `--kind confirm` question on it. `docket capacity --json` still lists it at its place and `docket ready --go` still says it waits for a slot. File a `--kind design` question on it: it leaves the line (the owner's pick is pending), and returns when the question is withdrawn. Tests in the slot reading for both cases.

## Visual change
No

## Details
Seen 2026-12-21: owner chat filed docket-q-c083a20844ea7f70 on docket-1ph.9 at 11:42 and the ticket left the queue at once (pickup went from waiting_for_slot to needs_design, absent from `docket capacity` waiting); withdrawing it at 11:43 put it back. The coordinator saw the same absence and could not tell why.

Cause: `design_round` in `crates/docket-cli/src/output.rs` requires that no question of any kind is open on the ticket (`open_question(...).is_none()`), where decision 20 only means the design pick ("a design round joins by itself, not while the owner's pick is pending"). Narrow it to an open design question. Say in `docket ready --go` why a design ticket is out of the line when it is.

## Notes
- 2026-12-22 user: [instruction 10fcf123bb94] Owner (2026-12-22, owner-chat) asked what happened to this ticket; the window shows it Stalled, "No coordinator handoff recorded". Pickup is turn_ended: the build finished its turn about 18 hours ago and no coordinator step followed (it was not one of the builds stopped or resumed for the 2026-12-21 pause, so the pause gives no reason to leave it). Terminal t678 is live, pi done. Last record: build started 2026-12-22T00:13Z, no gate record since. Read the terminal and its report, then gate and review it or send it back.
- 2026-12-22 user: [instruction 10fcf123bb94 acting] coordinator t5cg reading t678
- 2026-12-22 user: [instruction 10fcf123bb94 done] report at d42f403f reviewed and accepted; queued for publish
