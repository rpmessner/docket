---
id: docket-5h3
title: "Pull requests: advisory checks warn instead of blocking Approve (Mac check first)"
type: task
status: closed
priority: 2
parent: null
blocked_by: []
related: ["docket-lqi.20"]
supersedes: []
discovered_from: null
labels: ["design"]
created: 2026-12-15
closed: 2026-12-15
close_reason: "A failed check listed in docket.toml advisory_checks shows as a warning line and does not block Approve; required failures block as before; the coordinator is asked once to file a ticket. Owner picked Warning line. Gate 0."
---

## For you
A red Mac check on a batch into main is shown as a warning on the pull request card and does not stop you approving it, as you decided ("Warn only", docket-q-299600a98dbe1686).

## Why now
Today docket treats any failed check as "Checks failed" and makes Approve unavailable, so a red Mac check would block the batch, the opposite of your answer. Nothing has gone into main since the Mac check was limited to batches, so this has not bitten yet.

## Touches
- Project settings: a list of check names that are advisory (the Mac job to start with)
- Pull request cards: an advisory failure shows as a coloured warning line naming the check, with a link to it; Approve stays available
- The coordinator is told about the failure so a ticket gets filed for it

## Leaves alone
- Every other check: a failure still makes Approve unavailable
- The merge guard and what counts as your approval
- When the Mac check runs

## How to check
On a disposable pull request with the Mac check failing and the others green, the card shows the warning and Approve works. With a non-advisory check failing, Approve is unavailable as now.

## Risk or cost
A real Mac breakage can reach main; the warning and the filed ticket are the only brakes.

## Visual change
Yes

## Notes
- 2026-12-15 docket: Backlog: Deferred by request
