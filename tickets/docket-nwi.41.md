---
id: docket-nwi.41
title: "docket stalled --json names the job kind of each ticket waiting for a slot"
type: feature
status: closed
priority: 2
parent: docket-nwi
blocked_by: []
related: []
supersedes: []
discovered_from: null
labels: []
created: 2026-12-21
closed: 2026-12-22
close_reason: "Merged in #514: docket stalled --json reports which slot job each ticket waits for (slot_waits)"
stage: "end"
---

## For you
A reviewed build that is waiting in the slot line for its next round stops being flagged as an unreported build every time a coordinator ends a turn on a busy machine.

## Why now
2026-12-21: the coordinator's stop check blocked five stops in a row with "Unreported builds: docket-sux" although docket-sux was reviewed and second in the slot line for its fix round. The check filters queued tickets with a second read, `docket capacity --json`, which took about 10 seconds at load 27 and ran out of the check's time budget. Asked by the skills coordinator from its fix: `docket stalled --json` already labels a row `waiting_for_slot` from the standings snapshot it reads, but drops the job kind, so a consumer cannot tell a fix-round wait from any other. Detail: skills repo, `builds/sk-xr6.55/report.md`, "Remaining work".

## Touches
`docket stalled --json`: an optional top-level `slot_waits` array of `{ticket, job}`, taken from the standings snapshot the command already reads, with the existing job kind wire values, for tickets whose standing is waiting only. Omitted when empty.

## Leaves alone
The slot rules and ranking; `docket capacity --json`; the skills-side reader, which adopts the field afterwards.

## How to check
CLI tests: a ticket waiting for a fix round appears in `slot_waits` with job `fix_round`; a granted or running ticket does not appear; with nothing waiting the key is absent; the command reads the standings once and makes no second capacity read.

## Risk or cost
Small; an additive JSON field. It joins the consumer contract docket-nwi.35 introduces.

## Visual change
No

## Notes
- 2026-12-21 user: [instruction 6475f5cb88f4 stop round 1 terminal t67j] Owner (2026-12-21 21:02 UTC, owner-chat): pause all build sessions, "Stop everything". Interrupt this build where it stands; do not continue, send back, relaunch or launch anything new in this repo until the owner says to resume. Desktop load average is 48 and the Omarchy menus have stopped responding.
- 2026-12-21 user: [instruction 6475f5cb88f4 acting] checking t67j
- 2026-12-21 user: [instruction 6475f5cb88f4 paused] t67j state=live status=None held: stop not confirmed
- 2026-12-22 user: [instruction 6475f5cb88f4 done] lookup 2026-12-22: build , not running a gate; held since the stop
- 2026-12-22 user: [instruction 54ee861a9c83] resume docket-nwi.41
- 2026-12-22 user: [instruction 54ee861a9c83 acting] owner accepted resume question docket-q-488650b091db8ff1
- 2026-12-22 user: [instruction 54ee861a9c83 done] owner accepted docket-q-488650b091db8ff1 on 2026-12-22; stop completed; builds resume one at a time on slot grants
- 2026-12-22 user: [instruction 8468a2190227] Owner (2026-12-22, owner-chat): "resume". Lift the hold placed for the 2026-12-21 21:02 "Stop everything" pause and carry on with this build from where it stopped (resume, or relaunch if its session is gone), within the normal build limit and slot order. The owner did not lower the limit. Watch desktop load: the pause was for load 48 and fork failures.
- 2026-12-22 user: [instruction 8468a2190227 acting] resuming per owner: no stop hold remains; continuing within slot order
- 2026-12-22 user: [instruction 8468a2190227 done] merged in #514 on owner Approve; ticket closed
