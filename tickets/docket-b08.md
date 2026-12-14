---
id: docket-b08
title: "Every Go mark shows what happened to it: picked up, held with a reason, or nobody has it"
type: feature
status: closed
priority: 1
parent: null
blocked_by: []
related: []
supersedes: []
discovered_from: null
labels: []
created: 2026-12-13
closed: 2026-12-13
close_reason: "Approved tickets show building, held, waiting on you or unclaimed; coordinators record holds; unclaimed work is flagged; no re-announcement while held or in question; gate passes."
---

Owner, 2026-12-13: 'I'm more interested in the gaps in skills/harness that allow things to be marked go but nothing picks them up.'

Today a Go mark is a message to a live session. Nothing records that the coordinator saw it, started it, or decided to hold it, so approved work that is waiting for a real reason looks the same as approved work nobody has. Snapshot when filed: eight approved tickets ready across three repos, none building: three waiting on steps only the owner can do, one waiting on another repo's ticket, one held by the coordinator for re-scoping, three in skills unknown from here.

## Acceptance
- [ ] A coordinator can record a hold on an approved ticket with a reason and what it waits for (the owner, another ticket in any repo, a re-scope); a command, written to the record or the git-folder store as the three-kinds rule decides.
- [ ] The window shows each approved ticket as one of: building (live build), held (reason shown), waiting on you (owner step, with the step), or unclaimed.
- [ ] Unclaimed for longer than a set time is flagged on the repo button and in Go, and says which coordinator was told and when.
- [ ] Approved-and-waiting-on-owner items appear in Decisions so the owner sees what is his to do.
- [ ] A ticket whose own question or pull request is open is not announced again as ready.
- [ ] Skills side (separate ticket there): coordinators record a hold or start a build for every wake-up line, in the same turn.
