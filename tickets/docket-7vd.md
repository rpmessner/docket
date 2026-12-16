---
id: docket-7vd
title: "All projects: Decisions hides Your steps, Work approvals and Answered without saying so"
type: bug
status: closed
priority: 1
parent: null
blocked_by: []
related: ["docket-fn8","docket-ho9"]
supersedes: []
discovered_from: null
labels: ["design"]
created: 2026-12-15
closed: 2026-12-15
close_reason: "Pull request 219 merged: all five Decisions tabs under All projects with a project chooser; routes land on the owning project. Gate 0."
---

## For you

With All projects selected, Decisions shows only Questions and Pull requests. Your steps, Work approvals and Answered are gone and nothing says why or how to get them back. After this, either those three work across all projects, or the window tells you plainly to choose a project and lets you do it in one click.

## Why now

On 2026-12-15 you were asked to move docket-fn8 to Backlog and twice could not find the button: "i still don't see any way to do this in the interface". A build reproduced your case: with one project selected the button is there; with All projects selected the Work approvals tab does not exist. The only place that says "Choose a project for Your steps, Work approvals and Answered" is the spec (section 44); the window says nothing. The top-level counts still include those items, so the number invites you in and the tab is missing.

## Touches

Decisions under All projects: which tabs exist, what each shows, and the wording when a view needs one project. Possibly the combined lists themselves (steps, approvals and answered across projects), each row naming its project.

## Leaves alone

What approval, parking and steps do, and who may do them. Decisions with one project selected. The other machine's views.

## How to check

Select All projects and open Decisions. Either Your steps, Work approvals and Answered are there with every project's items, each marked with its project; or each of the three is shown as a tab that says which project to choose and switches to it on click. In both cases a count in the bar never points at something you cannot open.

## Risk or cost

Combined Work approvals means Approve all ready and the receipts must stay per project, which is real work in the approval code; the hint-only version is small. This needs your pick between them, with pictures, before building.

## Visual change

Yes

## Notes
- 2026-12-15 docket: Backlog: Deferred by request
