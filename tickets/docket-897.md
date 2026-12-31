---
id: docket-897
title: "Try again on a ticket foreman could not finish"
type: feature
status: deferred
priority: 2
parent: null
blocked_by: []
related: []
supersedes: []
discovered_from: null
labels: ["design"]
created: 2026-12-30
closed: null
close_reason: null
---

## For you
When foreman fails or stops a ticket, its card says so and has a Try again button. You no longer move it to Backlog and back to Ready.

## Why now
On 2026-12-30 dot-p3r failed to start because of a foreman bug. After the bug was fixed, docket would not offer it again until the owner moved it to Backlog and approved it a second time.

## Touches
The card and ticket view in the window, and the check that skips a ticket whose last run failed (`stopped_since` in the connect ledger).

## Leaves alone
Only the owner can retry. Foreman does not retry by itself.

## How to check
Fail a run in a scratch project. The card shows the failure and Try again; pressing it offers the ticket to foreman once.

## Risk or cost
Low.

## Visual change
Yes
