---
id: docket-dnc.24
title: "Triage view: see tickets by age and staleness"
type: feature
status: closed
priority: 2
parent: docket-dnc
blocked_by: []
related: []
supersedes: []
discovered_from: null
labels: []
created: 2026-12-13
closed: 2026-12-13
close_reason: "Timeline merged earlier; triage actions (Still wanted, Defer, Close as stale) from the Timeline and the command line, with Undo and notices; gate passes."
---

## What to build
Ryan, 2026-12-13: "i'd like to also come up w/ a way to visually triage by date/staleness". Backlogs hold tickets that are out of date; the Board and Graph show state and dependencies but not time.

Design first: mock-ups for Ryan to react to (builds/<this ticket>/evidence/). Then a spec for what docket computes (created, last touched from git history and notes, how long in its current status, how long ready and unclaimed) and how the window shows it.

## Acceptance
- [ ] Ryan picks a direction from the mock-ups
- [ ] The age facts are available from the command line as JSON before the window uses them
- [ ] A triage action from the view (close as stale, defer, still wanted) is decided: the window makes one write today (answers); this would be a second

## Notes
- 2026-12-13 user: 2026-12-13: Ryan picked design A, the timeline of created, last note and last change (question docket-q-64c48439978f6059), over the recommended C.
- 2026-12-13 user: 2026-12-13: Timeline screen merged (PR #44) with the idleness fallback (PR #46). Remaining for this ticket: triage actions (still wanted, defer, close) from the Timeline; not started, needs Ryan's decision on which actions.
- 2026-12-13 user: 2026-12-13: owner picked A in docket-q-a5a6dd151d31c9d0: three buttons on a Timeline row (Still wanted, Defer, Close as stale).
