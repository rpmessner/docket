---
id: docket-sh3
title: "Make my_mac and the desktop meet rule 1 so far approval can switch on"
type: epic
status: closed
priority: 2
parent: null
blocked_by: ["docket-vbl"]
related: []
supersedes: []
discovered_from: null
labels: []
created: 2026-12-17
closed: 2026-12-19
close_reason: "out of scope: owner parked signed far approval 2026-12-19 (via docket-chat): 'I don't think I really need to be able to actually say merge from them, I can always just go to the gh console and merge there from any machine, all I really need is a link to it.' Replaced by docket-ocg. Agent user and agent GitHub account kept."
---

## For you
my_mac can actually approve the desktop's pull requests: the machines meet rule 1 of docket-q-48bf40d57af0249a (signing key and verifier out of agents' reach), so the signed far approval built in docket-vbl switches on.

## Why now
Owner, 2026-12-17 (docket-q-c8de38372ce1b5c7, answer 1): docket-vbl is built behind the rule 1 gate and stays off until a machine meets it. Neither my_mac nor the desktop has OS confinement for agents or a hardware-held key today.

## Touches
Agent confinement on my_mac and the desktop (dotfiles), key storage (Secure Enclave/Keychain on the Mac, TPM on Linux), and docket's provider for each. Spec: docs/specs/signed-far-approval.md, Open questions and threat list.

## Leaves alone
The approval protocol itself (docket-vbl).

## How to check
On each machine, an agent session can neither read the key nor drive the approving window; the rule 1 gate reports the machine as ready; an owner trial approves a desktop pull request from my_mac.

## Risk or cost
High: security boundary across two OSes and the dotfiles repo; needs a spec first.

## Visual change
No

## Notes
- 2026-12-17 docket: Backlog: Created without an approved epic
- 2026-12-18 user: 2026-12-18: owner ran agent-user-setup on the desktop; agent-user-check reports Dual (user ready, owner records owner-only, no agent-user processes yet).
