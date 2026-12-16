---
id: docket-4kb.9
title: "Backlog tab is empty while nine Backlog tickets exist: show every Backlog ticket there"
type: bug
status: closed
priority: 1
parent: docket-4kb
blocked_by: []
related: []
supersedes: []
discovered_from: null
labels: ["design"]
created: 2026-12-15
closed: 2026-12-15
close_reason: "Pull request 233 merged: Backlog tab lists every Backlog ticket with row actions and Approve epic + N; combined gate 0; installed at 3bc6d6b."
---

## For you

The Backlog tab lists every ticket whose status is Backlog. Ones you have not decided on yet are marked as new and can be approved or kept from there.

## Why now

On 2026-12-15 nine tickets (docket-4kb and its children) were filed in Backlog and the Backlog tab showed nothing. You wrote: "how are they in the backlog? the backlog tab for docket is completely empty", and when told they sit only under Work approvals until decided: "that is not right". The tab uses `decided_backlog`, which drops any ticket that still needs a decision (`crates/docket-window/src/backlog.rs:119,603,629`; `crates/docket-core/src/backlog.rs:79`).

## Touches

The Backlog tab rows and count. First reproduce with a copy of this repository tickets in an offscreen window, and record what Work approvals shows for the same nine, in a selected project and under All projects.

## Leaves alone

Who may approve or park work. Work approvals keeps listing new tickets.

## How to check

With nine new Backlog tickets and two kept ones: the Backlog tab shows eleven, the nine marked new; the tab count says eleven; Work approvals shows the same nine.

## Risk or cost

The same ticket appears in two places; the mark must make clear why.

## Visual change

Yes

## Notes
- 2026-12-15 docket: Backlog: Deferred by request
