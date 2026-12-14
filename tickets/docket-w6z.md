---
id: docket-w6z
title: "Two approval records for pull requests (a confirm question for repos, a JSON record for watched repos)"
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
close_reason: "docs/specs/pull-approval.md compares the two approval records, records the three owner decisions (one record; watched repos mergeable after exact-version tests on both guards; keep the approval-question check) and states the one merge check; slices filed as docket-uj3 and docket-of9, the far slice is docket-4bo.12. Open: nothing in this ticket."
---

## Why
Critique point 14. Approving a pull request writes a `confirm` question in a docket repo and a separate JSON record in a watched repo; merging needs a four-field check; agents filed merge asks as questions often enough that `question new` now refuses certain words. docket-fq7 ties both records to the head commit but keeps both.

## What
Decide whether there should be one approval record and one `docket pull show` that answers "may this merge, and why". This changes what the merge guards in dotfiles and skills read, so it is a design question first: spec it before building.

## Acceptance
- [ ] A short spec: one record or two, with the guard change it needs
- [ ] The owner chooses; build tickets follow

Source: the outside design critique of 2026-12-14 (a subagent playing a blunt product designer, read-only, from the spec, README, window code and about 20 captures of made-up data). Each claim below was "seen in a capture" or "read in code" by the reviewer; re-check it against the current window before building, since several pull requests have merged since.

## Notes
- 2026-12-14 docket: Backlog: Deferred by request
