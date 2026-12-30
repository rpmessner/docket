---
id: docket-wt0
title: "The Local count matches the cards you can answer"
type: bug
status: closed
priority: 2
parent: null
blocked_by: []
related: []
supersedes: []
discovered_from: null
labels: []
created: 2026-12-29
closed: 2026-12-29
close_reason: "Merged in #692: Local count matches All decisions; clicking Local opens All projects"
---

## For you
The number on Local, and on each project, counts only what you can see and act on in All decisions. Questions you set aside with Not now are no longer counted.

## How to check
1. With one open question, Local shows 1 and All decisions lists 1.
2. Choose Not now on it: Local shows no number and All decisions is empty.
3. The question is still under History, Set aside, and can be answered there. If it is reopened, the number comes back.
4. The project picker and another machine's tab follow the same rule.

## Visual change
No

## Details
`waiting` in `crates/docket-window/src/questions.rs` accepts `Open` and `SetAside`; `open_decision` just below it accepts only `Open`. `waiting_count` uses the first, and `local_machine` in `crates/docket-window/src/machines/view.rs` adds it to the Local number. On 2026-12-29 the number was 2 with no card shown: one set-aside question each in docket and foreman. Check the other callers of `waiting` before changing it, because some decide whether a ticket still has an unanswered question, and that must not change.

- [ ] A window test covers the count before and after Not now, and after reopening

## Notes
- 2026-12-29 user: Second cause, found 2026-12-29: Local adds up every project, but All decisions, History and Set aside list only the selected project. With docket selected, the owner could not find the foreman question behind the number, even under History, Set aside. So the number must also lead to its cards when they belong to another project: clicking it should open All projects with those cards listed.
