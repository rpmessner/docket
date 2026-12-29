---
id: docket-boo.1
title: "One state for every ticket, as a command"
type: feature
status: closed
priority: 2
parent: docket-boo
blocked_by: ["docket-075"]
related: ["docket-q9m.4"]
supersedes: []
discovered_from: null
labels: []
created: 2026-12-26
closed: 2026-12-27
close_reason: "Merged in #634: one state decision for every open ticket and the read-only state command"
stage: "end"
---

## For you
One read-only command lists every open ticket, in one project or all of them, with its state, its reason and how long it has been there.

## Why now
Docket's views use different rules and disagree about the same ticket. Everything else in this epic reads this one answer.

## Touches
- One new place that decides a ticket's state
- A new read-only command

## Leaves alone
- What any view shows today
- Pull requests and the start order, which come next
- Slot records and notices: the command writes nothing

## How to check
Run the command for all projects and compare a few tickets with what you know. Run it several times: nothing in docket changes.

## Risk or cost
Medium. The order of the rules decides every later screen, so it is tested case by case.

## Visual change
No

## Details
Decisions 1 to 4, 6, 7 and 33. Rows 7 to 11 of the table in decision 3 belong to the next ticket.

**Produces:** one function from a ticket's facts to its state, reason, cause and start time; and the command's data form.

- [ ] A table of cases covers every row it owns, and every pair of neighbouring rows that can both match
- [ ] The clocks use saved records only (decision 6), tested with a test clock; with no start time there is no time and no Stuck by the clock
- [ ] Herdr not answering: the last answer and its age, and nothing new becomes Stuck (check 7)
- [ ] Repeated runs change no slot record and send no notice (check 10)
- [ ] The state rules follow the pattern in the design pack and keep its checked rules
- [ ] Time to open the Board for all projects today is measured and saved, as the baseline for check 9

Spec: docket `docs/specs/home.md`. Design pack: docket `docs/specs/home.design.md`. Both approved in docket-q-db6e47c0565b684f; this breakdown in docket-q-0ef0f70a6ef8a409. Mockup: layout B, picked in docket-q-60d972c9905a2085.

## Notes
- 2026-12-26 docket: Backlog: Deferred by request
