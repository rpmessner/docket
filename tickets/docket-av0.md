---
id: docket-av0
title: "One \"needs you\" number per project instead of up to four unlabelled coloured badges"
type: task
status: closed
priority: 2
parent: null
blocked_by: []
related: ["docket-akf"]
supersedes: []
discovered_from: null
labels: []
created: 2026-12-14
closed: 2026-12-14
close_reason: "A project button shows one neutral needs-you number (questions + steps + pull requests + Go), clicking it opens Decisions; sub-tabs show plain counts and all four fit; status colours have one meaning each, written in the spec, and other uses became text; gate exits 0. Open: errors and warnings are now marked by words alone (flagged for the owner on the pull request); stacked on pull request 145."
---

## Why
Critique point 6. A project button can carry four coloured circles with no labels (blue, pink, yellow, green), repeated on the Decisions tab and each sub-tab. The three colours also mean other things: pink is Blocked and Backlog; yellow is Building, pull requests, idle and stalled; green is Ready, Go and the progress bar.

## What
One number per project meaning "needs you", with the breakdown inside the project. Decide what each colour means once and use it for nothing else.

## Acceptance
- [ ] A project button shows at most one count; the breakdown is one click away
- [ ] Each status colour has one meaning, written in the spec
- [ ] Before and after captures at 658 and 1198

Source: the outside design critique of 2026-12-14 (a subagent playing a blunt product designer, read-only, from the spec, README, window code and about 20 captures of made-up data). Each claim below was "seen in a capture" or "read in code" by the reviewer; re-check it against the current window before building, since several pull requests have merged since.

## Notes
- 2026-12-14 docket: Backlog: Deferred by request
