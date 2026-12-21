---
id: docket-krs
title: "Pull request card: show approvals whose notice gave up as not delivered"
type: feature
status: closed
priority: 3
parent: null
blocked_by: []
related: ["docket-8cn","docket-8pu"]
supersedes: []
discovered_from: null
labels: ["design"]
created: 2026-12-18
closed: 2026-12-21
close_reason: "PR #469 approved and merged at ef51ca54; installed (receipt generation 64 at 87e8c8a9); gate passed"
stage: "end"
---

## For you
When docket gives up retrying an approval's notice (the retry cap was reached and delivery is uncertain), its pull request card shows it as not delivered, so you know the coordinator may not have heard. Today the card looks the same as a delivered approval.

## Why now
Left open by docket-8cn, which made approval notices retry with a cap. Carried again in docket-8pu's report.

## Touches
The pull request card's approval state in the window, and the deferred-notice store's capped state.

## Leaves alone
Retry timing and the cap, notice wording and routing.

## How to check
A window test approves a pull request whose coordinator stays unreachable until the cap. The card then shows the not-delivered state, and a later successful resend clears it.

## Risk or cost
Small, but visible: it needs a picture round.

## Visual change
Yes

## Notes
- 2026-12-18 docket: Backlog: Created without an approved epic
