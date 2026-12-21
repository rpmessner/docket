---
id: docket-yz6
title: "A hold the window can't read fails the whole project"
type: bug
status: closed
priority: 2
parent: null
blocked_by: []
related: []
supersedes: []
discovered_from: null
labels: ["design"]
created: 2026-12-18
closed: 2026-12-20
close_reason: "Merged as pull request 449."
stage: "end"
---

## For you
On another machine the CLI was newer than the window. A coordinator wrote condition holds with the new recheck field (docket-e65); the older window refused the unknown field, and the whole project failed to load on Board and Questions. One unreadable record should not take a project down: the window shows the rest, marks only that ticket's hold as unreadable, and says to update.
## Why now
Records written by a newer CLI are normal during an update; this blanked a project.
## Touches
How the window and CLI read holds (and the other per-ticket records under .git/docket: Go marks, questions, steps): an unreadable record is skipped and reported per ticket, not an error for the project. Whether readers ignore unknown fields or keep refusing them per record is the builder's call, but an unknown field must never let a record mean more than it says.
## Leaves alone
Owner approvals and merge receipts: those stay fail-closed.
## How to check
In a scratch repo, a hold file with an extra unknown field: the Board and Questions load, the other tickets show normally, and that ticket shows its hold as unreadable with a hint to update.
## Risk or cost
Small to medium; must not loosen approval records.
## Visual change
Yes

## Notes
- 2026-12-18 docket: Backlog: Created without an approved epic
