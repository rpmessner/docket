---
id: docket-1ph.6
title: "Phone inbox: Approve a pull request at the exact head shown"
type: feature
status: closed
priority: 2
parent: docket-1ph
blocked_by: ["docket-1ph.2","docket-1ph.3","docket-1ph.4"]
related: []
supersedes: []
discovered_from: null
labels: []
created: 2026-12-20
closed: 2026-12-24
close_reason: "merged #591 as d410f7c37eef79757698c2b721cc548ee17edde9"
stage: "end"
---

## For you
In the verified owner-only setup, Approve a pull request from your phone, for exactly the head you saw.

## Why now
Phone inbox spec, decision 5.

## Touches
Approve in the phone inbox: details show project, title, URL, review references and the full head. Approve needs a separate deliberate confirmation, and is never the default action. At save time docket rereads the pull request live and rechecks the head and eligibility the same way the window's Approve does, through the shared operation, passing only the displayed head.

## Leaves alone
The merge verdict, merge command, receipt format and carries. The phone never merges.

## How to check
On a disposable PR at A: Approve A from the phone; docket pull show reports A and owner_approved, and the merge guard accepts only its normal pinned command at A (no live merge). In a fresh fixture, advance to B before the confirmation or the live check, then confirm: no receipt for A or B, the refusal 'Pull request changed. Nothing approved. Review the new head.', and B shown on redraw. Existing carries, stale approvals and other verdicts are unchanged. Accepted after your phone walkthrough with test data.

## Risk or cost
High: Approve feeds merges.

## Visual change
No

## Details
Interfaces: consumes the owner-boundary check (docket-1ph.2) and the shared Approve operation (docket-1ph.3); adds to the review and saving states of the read-only inbox (docket-1ph.4).
