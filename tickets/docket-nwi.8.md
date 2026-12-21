---
id: docket-nwi.8
title: "Project priority for spare build slots"
type: decision
status: closed
priority: 2
parent: docket-nwi
blocked_by: []
related: []
supersedes: []
discovered_from: null
labels: ["wayfinder:grilling"]
created: 2026-12-18
closed: 2026-12-18
close_reason: "One guaranteed slot per unparked project, outside the build limit; spare slots strictly by an owner-ordered project list; finishing work first; set in the window."
---

## For you
Decide how project priority shares out the spare build slots.

## Why now
Owner, 2026-12-19: "I'd like to be able to prioritize projects so that while one might still be made available to all projects not parked, the rest can be filled from prioritized project". The fair-share answer (docket-nwi.5) gives every counting project one guaranteed slot, then fills spare slots by global ticket rank (finishing, unblockers, priority, time since Go). Nothing ranks projects against each other, and it doesn't say whether parked projects count.

## Touches
Nothing: this ticket records a decision.

## Leaves alone
Code. Decisions only.

## How to check
The answer is noted here and summarised on the map, and docket-nwi.5's spare-slot rule is updated to match.

## Risk or cost
One session.

## Visual change
No

## Details

### Question
1. Parked projects: does a parked project lose its guaranteed slot (and get no spare slots) until it's resumed? Recommended: yes; its running builds finish, nothing new starts.
2. Project order: is it a ranked list of projects the owner sets (docket first, then skills, ...) or a priority level per project (high, normal, low)? Recommended: an ordered list, since it says exactly who wins a spare slot; projects not on it go last.
3. Spare slots: after each unparked project's guaranteed slot, do all spare slots go to the top project that has startable Go work, then the next, or are they shared by weight? Recommended: strictly in order: the top project takes spare slots while it has startable work; the next gets what's left.
4. Within that: does finishing work in a lower project still beat new starts in a higher one? Recommended: yes, as docket-nwi.3 decided; finishing work never waits behind a new start.
5. Where it's set and changed: in the window (drag the project buttons, or a menu), stored in the machine's docket settings, not in each repo. Recommended: yes.

## Notes
- 2026-12-18 user: Owner answer (docket-q-670160757424c194): yes to all five, with a change: 'the build limit should only ever count slots past the guaranteed number; so the build limit will always be total - number of unparked projects'. Read as: each unparked project's guaranteed slot sits outside the build limit, so total concurrent builds = build limit + number of unparked projects. This replaces docket-nwi.5's 'the guarantee is met by a running build, so it isn't an extra slot' for counting. A project's first running build uses its guaranteed slot, and its further builds use the shared limit. 1) A parked project gets no guaranteed slot and no spare slots; its running builds finish. 2) You set an ordered list of projects; unlisted projects go last. 3) Spare (limit) slots go strictly in project order while the top project has startable Go work. 4) Finishing work in a lower project beats a new start in a higher one. 5) The order is set in the window and stored in the machine's docket settings.
