---
id: docket-8pu
title: "Journal every delivered notice; find the lost answer notice"
type: bug
status: closed
priority: 2
parent: null
blocked_by: []
related: []
supersedes: []
discovered_from: null
labels: []
created: 2026-12-18
closed: 2026-12-18
close_reason: "Merged as pull request 379."
stage: "end"
---

## For you
The window's journal records every notice it delivers (approvals and question answers), not only failures, so a missing notice can be told apart from one that was sent and ignored. This needs a new journal entry kind (for example NoticeSent); today the CLI summary fails on an unknown kind, so older readers on other machines must learn to skip unknown kinds first, in their own release, before the window writes the new kind.

Also find why a question answer's notice was lost on another machine (docket-8cn): answer notices already journal failures, so that loss had a different cause.

## Why now
docket-8cn fixed the silent approval losses but left success unlogged and the answer loss unexplained.

## Touches
The journal entry kinds, the CLI summary's reader, and the window's notice senders.

## Leaves alone
Notice wording and routing.

## How to check
A delivered approval and a delivered answer each leave a journal entry; an older docket reading a journal with the new kind skips it instead of failing.

## Risk or cost
Small to medium: a two-step rollout across machines.

## Visual change
No

## Notes
- 2026-12-18 docket: Backlog: Created without an approved epic
- 2026-12-19 user: 2026-12-19 coordinator: correction from docket-j7g. The report's claim that deferred approvals go through tell_pull is wrong for the replay path. wake/deferred.rs Record::replay sent without journaling, and resume read a stale in-memory book, so an approval refused while the coordinator was unreachable was never resent. Fixed in docket-j7g.
