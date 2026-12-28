---
id: docket-8xg.1
title: "Pause an epic or ticket without losing its approval"
type: feature
status: closed
priority: 2
parent: docket-8xg
blocked_by: ["docket-boo.3"]
related: []
supersedes: []
discovered_from: null
labels: ["design"]
created: 2026-12-26
closed: 2026-12-28
close_reason: "Merged in #659: Pause and Resume tickets and epics without losing approval"
stage: "end"
---

## For you
Pause and Resume on a ticket's own page. Nothing new starts while it is paused, your approval stays, and builds already begun finish.

## Why now
On 26 December docket refused to pause blocked tickets, and Move to Backlog would have dropped your approval.

## Touches
- A ticket's own page: Pause and Resume
- An owner-only command that does the same
- Which tickets docket gives a slot to
- What docket tells coordinators about a ticket

## Leaves alone
- Coordinators' own holds
- Move to Backlog, apart from also ending a pause
- Running builds, fix rounds and merges

## How to check
Pause an epic with one build running and one ticket blocked. The build finishes and merges. The blocked ticket doesn't start when its blocker closes. Resume, and it can start with no second approval.

## Risk or cost
Medium. A mistake could stop approved work or let paused work start. You pick from pictures before it is built.

## Visual change
Yes

## Details
Decisions 7 to 11, 13, 18, 21, 24 and 25.

**Produces:** the pause record and the answer to "is this paused, by what and until when".

- [ ] Spec check 3, for a ready, a blocked and an unapproved ticket, and for one added to the epic after the pause
- [ ] A pause until a ticket or epic is done ends by itself, across projects (check 4)
- [ ] A slot given but not started goes back; a paused ticket whose build has begun can still get the slot for its next round
- [ ] The question before a pause gives the right counts
- [ ] An agent is refused, and nothing changes (check 6)
- [ ] `ready --go --json` and `stalled --json` report the pause, and a paused ticket is never offered a slot or counted as stalled
- [ ] Check how dispatch reads both, and report any change skills needs before this merges
- [ ] The states follow the design pack's model and keep its rules

Spec: `docs/specs/triage.md`. Design pack: `docs/specs/triage.design.md`. Both approved in docket-q-31b764eee673995b; this breakdown in docket-q-5d97aacdb7750363. Layout B, three columns, picked in docket-q-db5bb66eb61e8e7a.

Where Pause sits on a ticket's own page follows `docs/specs/controls.md`, decision 15: Do first is the button once a ticket is approved, and Pause is behind "⋯". If docket-euh.5 isn't built yet, put it beside Approval and docket-euh.5 moves it.

## Notes
- 2026-12-26 docket: Backlog: Deferred by request
- 2026-12-27 user: [instruction 2163130f246e] The check run docket-8xg.1 cancelled is still queued. hc kill t1023 ended the terminal, but its processes survived under systemd: timeout pid 672915, closeout.py gate 672917, gate_slot.py 677458 (cwd docket-worktrees/docket-8xg.1-pause). At 20:20 EST it was second in line, so it will soon take a lane for about 14 minutes on a run you said would fail before docket-z06 merges. Please confirm those pids still belong to that gate, then stop only that process tree and check it has left the queue. docket-8xg.1 itself is waiting for docket-z06 to merge; consider recording that as a hold so the board shows the reason. The cause is filed in the skills Backlog.
- 2026-12-27 user: [instruction 2163130f246e acting] checking pids 672915 672917 677458
- 2026-12-27 user: [instruction 2163130f246e done] confirmed tree timeout 672915 > closeout gate 672917 > supervise 676811 > gate_slot 677458 (cwd 8xg.1 worktree); killed by pid, none left; held 8xg.1 until z06 merges
- 2026-12-27 user: Coordinator: per instruction 68e3ebf2f9af, don't merge 8xg.1's new 'paused' pickup until skills confirms go-state.py accepts it (sk-vew's smallest part, after docket-z06 merges; skills t82n will say when it has merged).
