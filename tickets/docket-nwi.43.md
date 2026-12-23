---
id: docket-nwi.43
title: "docket check accepts a Visual change answer of 'Yes: words' that docket reads as unanswered"
type: bug
status: closed
priority: 2
parent: docket-nwi
blocked_by: []
related: []
supersedes: []
discovered_from: null
labels: []
created: 2026-12-21
closed: 2026-12-22
close_reason: "Merged as #517 (58aa75d7): docket check refuses a Visual change answer of 'Yes: words' that docket would read as unanswered"
stage: "end"
---

## For you
A ticket's Visual change answer that starts with Yes but adds words ("Yes: the card shows …") is refused by `docket check` and `docket update`, instead of silently counting as no answer.

## Why now
2026-12-21: docket-p9m.23 had "Yes: <description>". Docket read it as unanswered (`visual: null`), so the ticket joined the slot line as a new build, not a design round, and the launcher refused its pictures round on the grant. The grant ran out unused, and it took a hold and release to rejoin as a design round. `docket check` passed throughout.

## Touches
The Visual change parser in docket-core and the check that reports ticket shape problems; `docket new --help` text if the error should point at it.

## Leaves alone
The accepted answers (Yes, No, Specified with quoted lines) and how they are stored.

## How to check
A fixture ticket with "Yes: words" under Visual change fails `docket check` with an error naming the ticket and saying to write Yes alone; "Yes", "No" and a Specified answer still pass.

## Visual change
No
