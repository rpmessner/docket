---
id: docket-n0r.9
title: "Settings reach your other machines"
type: feature
status: closed
priority: 2
parent: docket-n0r
blocked_by: ["docket-n0r.2","docket-n0r.5"]
related: []
supersedes: []
discovered_from: null
labels: ["design"]
created: 2026-12-25
closed: 2026-12-28
close_reason: "Merged in #633: settings sync across machines"
stage: "end"
---

## For you
Settings you save on one machine reach your others, and you are asked when two machines disagree.

## Why now
Until this is done, settings stay on the machine where you saved them.

## Touches
- Saving to a small private repository
- Small exceptions for one machine
- The question when two machines changed the same setting

## Leaves alone
- Projects that exist only on one machine, which keep their settings there
- Moving projects over, which does not wait for this

## How to check
Save a change here and see it on a second checkout. Change the same setting in both before they sync: the stricter one applies and you are asked which to keep.

## Risk or cost
You create one empty private repository when this ticket asks. Until then settings are saved on this machine only, and the screen says so.

## Visual change
Yes

## Details
Decisions 35, 36, 41, 42, 50.

- [ ] Different settings changed on two machines are combined
- [ ] Offline: saved here, says it has not reached the other machines, and syncs later
- [ ] Before a merge without Approve, settings are fetched once; if that fails, the last good copy applies
- [ ] States pictured: synced, saved here only, two machines disagree
- [ ] Agents are still refused after the move to the repository

Spec: docket `docs/specs/project-settings.md`. Design pack: docket `docs/specs/project-settings.design.md`. Both approved in docket-q-b9f60f3566fe6a31; this breakdown in docket-q-8d5e012a7f6c8fcb.

## Notes
- 2026-12-25 docket: Backlog: Deferred by request
- 2026-12-25 user: Design picked in docket-q-9f3783d66dae7568: A, status beside History in the header and disagreements in a banner under it (proposal 9f517305…). The build draws on the settings screen from docket-n0r.5, so it follows n0r.5. Still open from the mockup: whether 'Set up the repository' is a button on the screen or only the owner step from decision 50.
