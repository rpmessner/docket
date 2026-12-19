---
id: docket-sh3.4
title: "Desktop far service key in the TPM, sealed to the owner"
type: task
status: open
priority: 2
parent: docket-sh3
blocked_by: ["docket-sh3.2"]
related: []
supersedes: []
discovered_from: null
labels: []
created: 2026-12-18
closed: null
close_reason: null
---

## For you
The far service challenge and receipt-seal key lives in the desktop TPM 2.0, usable only by the owner, through a reviewed library; no key file. Spec: docs/specs/rule-1.md on spec/docket-sh3-rule-1 (approved, docket-q-522a3ac0a7ecd1d7).
## Why now
Owner approved the rule 1 spec for docket-sh3; this is one step in its order.
## Touches
docket provider for the desktop key; the deployment check reads its state.
## Leaves alone
my_mac; the receipt formats.
## How to check
From an agent shell the key cannot be used; the owner far service signs a challenge with it; no key bytes exist on disk.
## Risk or cost
Medium: hardware binding; fail closed if the TPM is unavailable.
## Visual change
No
