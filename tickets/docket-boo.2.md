---
id: docket-boo.2
title: "Pull requests and the start order in the ticket state"
type: feature
status: closed
priority: 2
parent: docket-boo
blocked_by: ["docket-boo.1"]
related: ["docket-q9m.4"]
supersedes: []
discovered_from: null
labels: []
created: 2026-12-26
closed: 2026-12-28
close_reason: "Merged in #644: ticket state shows pull requests and the real start order"
stage: "end"
---

## For you
Work you already approved stops saying "Review the pull request" and shows how long ago you approved it. On deck follows the order docket will really start things.

## Why now
On 26 December four pull requests you had approved sat unmerged for five hours, and no ticket view said so.

## Touches
- The shared ticket state and its command
- What `docket stalled` prints for people

## Leaves alone
- The data `docket stalled` gives to tools
- How docket orders waiting work
- Approvals and merging

## How to check
Approve a pull request and run the command: the ticket moves from Blocked to Finishing up and says when you approved it.

## Risk or cost
Medium. It reads GitHub and the slot line, which can be late or missing.

## Visual change
No

## Details
Rows 7 to 11 of decision 3, and decisions 5, 8 and 14.

**Consumes:** the state function from "One state for every ticket, as a command".

- [ ] The four pull requests of 26 December, replayed from saved records, show as Stuck with "Approved 5 h ago" (check 3)
- [ ] An approved pull request that must merge after another ticket is Blocked by that ticket
- [ ] A pull request that needs no approval counts its 2 hours from when it opened
- [ ] An approval that no longer covers the pull request puts it back to waiting for the owner
- [ ] On deck matches the order in which slots are then given, on a scratch setup (check 4)
- [ ] GitHub not answering: the last answer and its age
- [ ] `docket stalled` data for tools is unchanged, compared with saved output

Spec: docket `docs/specs/home.md`. Design pack: docket `docs/specs/home.design.md`. Both approved in docket-q-db6e47c0565b684f; this breakdown in docket-q-0ef0f70a6ef8a409. Mockup: layout B, picked in docket-q-60d972c9905a2085.

## Notes
- 2026-12-26 docket: Backlog: Deferred by request
