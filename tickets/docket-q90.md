---
id: docket-q90
title: "Work approval 3: show the full scope on the Work approvals card (layout B)"
type: feature
status: closed
priority: 2
parent: null
blocked_by: ["docket-jei","docket-yvy"]
related: ["docket-wzf"]
supersedes: []
discovered_from: null
labels: ["design"]
created: 2026-12-14
closed: 2026-12-15
close_reason: "Work approvals waiting cards show the whole proposal in Layout B before Approve; incomplete proposals show Not ready with named gaps and only Move to Backlog; Approve all ready counts only complete ones. Gate 0."
---

## For you
Read the proposal and its limits before you approve. Two shaded rows separate what changes from what stays put.
## Why now
The first line hides scope. The owner picked layout B with realistic wrapping in docket-q-ac12efa034767819.
## Touches
New and legacy waiting cards, their actions, bulk eligibility and rendered input tests at 658 and 1198.
## Leaves alone
Approved rows, pickup, the ticket reader, project counts and design or pull approval decisions.
## How to check
Render the full proposal, long risk, two gaps and short chore. Check scrolling, both named gaps, reader,
parking and Undo. Try individual and mixed bulk approval before repair, after a concurrent edit and after reload.
Only a complete unchanged ticket can receive Go.
## Risk or cost
Long answers push actions below the fold. Keep them after the answers so a risk cannot hide behind Show more.
## Visual change
Yes

Design: approved layout B, docket-q-ac12efa034767819 (mockups in builds/docket-wzf/design.html). Build in the Herdr look after docket-jei lands.
Spec: docs/specs/work-approval.md (pull request https://github.com/rpmessner/docket/pull/173).

## Notes
- 2026-12-14 docket: Backlog: Deferred by request
