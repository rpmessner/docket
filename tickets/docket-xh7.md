---
id: docket-xh7
title: "Turn on signed far approval: hardware keys and confinement checks"
type: feature
status: closed
priority: 2
parent: null
blocked_by: []
related: []
supersedes: []
discovered_from: docket-vbl
labels: []
created: 2026-12-18
closed: 2026-12-18
close_reason: "Duplicate of docket-sh3 (make my_mac and the desktop meet rule 1 so far approval can switch on), filed by mistake."
---

## For you
Approving a pull request from my_mac onto desktop works once both machines pass the checks signed approval waits for. Today every window shows 'Pair both windows to approve here' because the deployment gate is fail-closed (docket-vbl).
## Why now
docket-vbl merged the signed approval path, but it stays off until this lands.
## Touches
A non-exportable key provider per platform (Secure Enclave or Keychain on macOS, TPM2 on Linux), the OS confinement checks, and the deployment gate that lets docket pull pair succeed when both hosts pass.
## Leaves alone
In-window pairing (its own design round); the v1 receipt path.
## How to check
On my_mac and desktop, docket pull pair succeeds and the card shows Approve on desktop ready; approving records a v2 receipt that docket pull show reports as owner_approved, and the merge guards accept it. A host without the hardware key still refuses pairing.
## Risk or cost
Merge approval: a wrong check could let a copied key approve. Needs verify-merge and a live two-machine trial.
## Visual change
No

## Notes
- 2026-12-18 docket: Backlog: Created without an approved epic
