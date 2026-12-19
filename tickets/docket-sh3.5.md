---
id: docket-sh3.5
title: "my_mac: Approve on desktop needs Touch ID (Secure Enclave key)"
type: task
status: closed
priority: 2
parent: docket-sh3
blocked_by: ["docket-sh3.4"]
related: []
supersedes: []
discovered_from: null
labels: []
created: 2026-12-18
closed: 2026-12-19
close_reason: "out of scope: owner parked signed far approval 2026-12-19 (via docket-chat): 'I don't think I really need to be able to actually say merge from them, I can always just go to the gh console and merge there from any machine, all I really need is a link to it.' Replaced by docket-ocg. Agent user and agent GitHub account kept."
---

## For you
On my_mac, each Approve on desktop asks for Touch ID; the signing key is a non-exportable Secure Enclave P-256 key with a user-presence access control. Cancelling sends nothing. Spec: docs/specs/rule-1.md on spec/docket-sh3-rule-1 (approved, docket-q-522a3ac0a7ecd1d7).
## Why now
Owner approved the rule 1 spec for docket-sh3; this is one step in its order.
## Touches
docket provider for the macOS signer; every change on my_mac asked first.
## Leaves alone
Agent confinement on my_mac; the protocol.
## How to check
Approve on desktop prompts Touch ID; cancelling it sends nothing; a click driven without a finger fails.
## Risk or cost
Medium: my_mac changes need the owner each time.
## Visual change
No
