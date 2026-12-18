---
id: docket-sh3.1
title: "Desktop: an agent user with its own toolchains and shared checkouts"
type: task
status: closed
priority: 2
parent: docket-sh3
blocked_by: []
related: []
supersedes: []
discovered_from: null
labels: []
created: 2026-12-18
closed: 2026-12-18
close_reason: "Merged as pull request 362."
---

## For you
A separate Linux user, agent, exists on the desktop with its own home and toolchains (rustup, cargo, mise, node), and group write to the repo checkouts, so builds can run as agent. Owner records (docket data, approval store, pairing, install receipts) stay owner-only by file ownership. Spec: docs/specs/rule-1.md on spec/docket-sh3-rule-1 (approved, docket-q-522a3ac0a7ecd1d7).
## Why now
Owner approved the rule 1 spec for docket-sh3; this is one step in its order.
## Touches
Creating the user, its group and the shared checkout layout; a setup script the owner runs with sudo (asked first); file ownership of owner records.
## Leaves alone
Herdr, GitHub tokens, the window.
## How to check
From an agent shell: the gate passes in a shared checkout; writing ~/.local/share/docket or a Go mark as owner fails.
## Risk or cost
High: touches every checkout; the owner runs the sudo steps.
## Visual change
No
