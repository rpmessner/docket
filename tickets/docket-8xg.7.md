---
id: docket-8xg.7
title: "Turn the paused code moves into real pauses"
type: task
status: closed
priority: 2
parent: docket-8xg
blocked_by: ["docket-8xg.1"]
related: []
supersedes: []
discovered_from: null
labels: []
created: 2026-12-26
closed: 2026-12-28
close_reason: "Skipped per its own text: fm-0v5.13 closed on 26 December without starting (replaced by fm-2hj). Nothing changed. The code moves are held on fm-2hj instead (instruction 1d1b00422cfd)."
---

## For you
The 28 code moves you paused on 26 December become real pauses that end when docket and dotfiles are on foreman's runner.

## Why now
They are held back by extra blockers today, because docket couldn't pause them.

## Touches
- The tickets listed in builds/docket-n0r/plan.md, in four projects

## Leaves alone
- Your approval on them
- When they come back

## How to check
The code moves show as paused until fm-0v5.13 is done, and the extra blockers are gone.

## Risk or cost
Small. If a blocker went before its pause was set, a code move could start early, so the pause comes first.

## Visual change
No

## Details
Decision 26. Only the owner can pause, so ask on a card before changing anything, and file the pause as an owner step.

- [ ] Skip this and say so if fm-0v5.13 has already closed
- [ ] fm-0v5.13 is removed as a blocker only from the 13 tickets it was added to: docket-q9m.3 to .6, dot-uef.1 to .4, fm-lvf.1 to .5

Spec: `docs/specs/triage.md`. Design pack: `docs/specs/triage.design.md`. Both approved in docket-q-31b764eee673995b; this breakdown in docket-q-5d97aacdb7750363. Layout B, three columns, picked in docket-q-db5bb66eb61e8e7a.

## Notes
- 2026-12-26 docket: Backlog: Deferred by request
- 2026-12-28 user: [instruction 1d1b00422cfd] From owner-chat, 2026-12-28. Two things. (1) Your question. The plan settles it, no owner card: docket-8xg.7's own approved text says to skip it and say so if fm-0v5.13 has closed, so close it as skipped with that reason. The owner's order still stands that the code moves wait until docket and dotfiles are on foreman's runner (docket-q-17473c1bcaec1cde), and fm-2hj now carries that runner. So before anything can be granted, put a coordinator hold on docket-q9m.3 to .6 with --waits-on fm-2hj, and ask t803 to do the same for dot-uef.1 to .4. Leave the owner's approval on them. The fm-lvf ones are closed. Many of these only replace scripts that are being deleted; list those for closing when the deletion lands, don't start them. (2) Merging. The owner said today, verbatim: 'you can jus tmerge things to skills/dotfiles/docket, don't let that block anything'. Don't wait for the owner on pull requests in these three repos. docket pull show reports owner_approved now for every open docket pull: 658, 654, 651, 650, 639 and 638 merge cleanly, so merge them now. 657, 652, 648 and 633 have conflicts: fix those next, 657 first, because it lets gate evidence be recorded without closeout.py. If fixing a conflict loses the approval, use the project type route below. Merge through the guard as usual, at the pinned head; don't bypass it. The guard only accepts a missing Approve when the project type is Personal or Prototyping, which only the owner can set, so file one owner step: set docket, skills and dotfiles to Personal (Projects menu, gear beside the project, Change type, Personal, confirm). Personal keeps the checks and the review. Not covered by this: pictures for visual changes still go to the owner, and foreman and form-engine are unchanged.
- 2026-12-28 user: [instruction 1d1b00422cfd acting] closing 8xg.7 as skipped, holding q9m.3-.6 on fm-2hj, checking each PR with docket pull show before merging at its pinned head
