---
id: docket-boo.11
title: "\"Tests running\" on Home"
type: feature
status: closed
priority: 2
parent: docket-boo
blocked_by: ["docket-boo.10","sk-xr6.117"]
related: []
supersedes: []
discovered_from: null
labels: ["design"]
created: 2026-12-26
closed: 2026-12-29
close_reason: "Merged in #690: Home shows Tests running on Finishing up cards; docket-uba.2 carries it onto the board"
---

## For you
A ticket being tested says so, and for how long.

## Why now
A ticket waiting two hours for tests looks the same as one nobody is reviewing.

## Touches
- The shared ticket state
- Home's cards

## Leaves alone
- How tests are run or queued

## How to check
Start a test pass on a finished build. Its card says "Tests running" until the result is in.

## Risk or cost
Small. You pick from pictures before it is built, starting from layout B.

## Visual change
Yes

## Details
Decisions 35 and 36, and rows 6 and 13 of decision 3.

**Consumes:** the start line from the skills ticket "Dispatch records when a test pass starts".

- [ ] A running pass keeps a ticket out of Stuck; a start with no result after 45 minutes makes it Stuck
- [ ] Records without start lines still say "In review"
- [ ] Review with nothing recorded for 2 hours is Stuck, and not while a pass runs (check 6)

Spec: docket `docs/specs/home.md`. Design pack: docket `docs/specs/home.design.md`. Both approved in docket-q-db6e47c0565b684f; this breakdown in docket-q-0ef0f70a6ef8a409. Mockup: layout B, picked in docket-q-60d972c9905a2085.

## Notes
- 2026-12-26 docket: Backlog: Deferred by request
- 2026-12-26 user: Start line agreed with skills (sk-xr6.117): Stage log event row {"kind":"event","event":"check-start","check":"gate","head":<sha>,"stage":…,"foreman":…,"evidence":…}. Matched to the next {"kind":"check","check":"gate","head":<same sha>,"result":pass|fail}. head equals the result row's head (merge commit for publish/regate). No result after 45 minutes means killed.
