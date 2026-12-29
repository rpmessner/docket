---
id: docket-g4i
title: "Plan the Triage page that replaces Timeline"
type: decision
status: closed
priority: 2
parent: null
blocked_by: []
related: ["docket-boo"]
supersedes: []
discovered_from: null
labels: []
created: 2026-12-26
closed: 2026-12-26
close_reason: "Planning finished: Triage spec and design pack approved (docket-q-31b764eee673995b) and merged in #619 with epic docket-8xg and its tickets"
---

## For you
A plan for a Triage page that replaces Timeline: you put epics and tickets first, pause others, and see what holds up the ones you want first.

## Why now
You asked for it on 2026-12-26: Timeline gives you little, and you want to see "what's blocking the things I want done first from moving forward" and drive it from one place. The same day, docket refused to pause work that was already blocked.

## Touches
Planning only: the spec, the design pack and your answers.

## Leaves alone
All code. The build tickets are filed after you approve the spec.

## How to check
The spec and design pack match your answers, and you have approved them.

## Risk or cost
None from planning. The build is medium to large, because it changes the order builds start in.

## Visual change
No

## Details
Spec draft: `docs/specs/triage.md`. Design pack: `docs/specs/triage.design.md`. Mockups: `~/.cache/owner-chat/triage-mockups/index.html`. Handled in the owner's chat, not a dispatch build.

- [ ] Layout picked
- [ ] Rules answered
- [ ] Spec updated and approved
- [ ] Build tickets agreed and filed

## Notes
- 2026-12-26 docket: Backlog: Deferred by request
- 2026-12-26 user: Owner picked layout B, three columns (docket-q-db5bb66eb61e8e7a). Spec and pack updated; First cards now show their top two reasons. Owner-chat drives this ticket: no dispatch build is needed for any part of it. The hold on docket-q-2fba3e55c4d129a1 is right.
- 2026-12-26 user: [instruction f401dc2a1b20] The owner approved the Triage spec and design pack (docket-q-31b764eee673995b). Please commit and publish docs/specs/triage.md, docs/specs/triage.design.md and the records of docket-g4i in a docs pull request, as was done for Home in PR 617. Keep the hold on docket-g4i: no dispatch build. Leave the ticket open; owner-chat is still agreeing the build tickets.
- 2026-12-26 user: [instruction f401dc2a1b20 acting] docs PR from temp worktree
- 2026-12-26 user: Planning done. Build tickets filed as agreed in docket-q-5d97aacdb7750363: epic docket-8xg with docket-8xg.1 to .7, all in Backlog and not approved.
- 2026-12-26 user: [instruction 9184af4b5bec] Planning for Triage is finished. Commit the new records for docket-8xg and docket-8xg.1 to .7, the edit to docket-boo.4 (Timeline left out, agreed in docket-q-5d97aacdb7750363) and builds/docket-g4i/plan.md, with the docs pull request from f401dc2a1b20 or after it. Once the spec and pack are on main, close docket-g4i and drop its hold. The epic waits for the owner to approve it in Work approvals: file no step or question for that.
- 2026-12-26 user: [instruction f401dc2a1b20 done] PR #619 opened (docs/specs/triage.md, triage.design.md, tickets/docket-g4i.md); hold kept; ticket open
- 2026-12-26 user: [instruction 9184af4b5bec acting] adding records to PR #619
- 2026-12-26 user: [instruction 9184af4b5bec paused] records committed to PR #619 (25e0a9e9); close docket-g4i and drop hold after #619 merges
- 2026-12-26 user: [instruction 9184af4b5bec done] lookup PR #619 MERGED at 63525811 with specs, docket-8xg records, boo.4 edit and plan; no docket-g4i hold; docket-g4i closed
