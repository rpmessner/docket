---
id: docket-79v.1
title: "Ticket form: short form for bugs and chores, a marker for a look you specified, and a reason when Approve is refused"
type: task
status: closed
priority: 2
parent: docket-79v
blocked_by: []
related: []
supersedes: []
discovered_from: null
labels: []
created: 2026-12-16
closed: 2026-12-16
close_reason: "Merged as pull request 259 at eec288a; combined gate exited 0; short form, Specified answer and refusal reason covered by table tests."
---

## For you

Three changes to how tickets are filed and approved. A bug or chore needs only For you, How to check and Visual change. A ticket that changes the look can say you already specified it, quoting your words, and then needs no mockup round. When the window refuses your Approve on a ticket because its form is incomplete, it says which heading is missing.

## Why now

You chose this cut on 2026-12-16 in question docket-q-b7a29bbe65677737 (the process check, docket-79v). The divider fix (docket-4kb.26) needed a mockup round for a look you had already described; small bug tickets carried filler under four headings; the dotfiles coordinator reported an Approve silently refused for missing headings.

## Touches

`docket new` and `docket update` validation; the proposal-complete check behind Approve in Work approvals; `docket ready --go --json` pickup for a ticket with the new marker (it must not report needs_design); help text and the docs.

## Leaves alone

Features and epics keep all seven headings. Mockup rounds stay for visual changes without the marker. Nothing about pull request approval changes.

## How to check

File a bug with three headings: accepted; a feature with three: refused naming the missing ones. File a visual ticket with the marker and a quote: pickup is unclaimed, not needs_design; without a quote: refused. In the window, Approve on an incomplete ticket shows the missing heading.

## Risk or cost

Medium: the skills launcher and publish step read these fields, so the exact shape is agreed with the skills coordinator before merging.

## Visual change

No

## Notes
- 2026-12-16 docket: Backlog: Deferred by request
