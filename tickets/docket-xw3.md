---
id: docket-xw3
title: "Owner answers are verifiable: an agent cannot forge an owner's answer or Go mark"
type: decision
status: closed
priority: 2
parent: null
blocked_by: []
related: []
supersedes: []
discovered_from: null
labels: []
created: 2026-12-13
closed: 2026-12-13
close_reason: "Decided: option A. Research merged in pull request 76; guards tracked in dotfiles dot-s3c and the skills repo."
---

Found by the dot-v8o build 2026-12-13: 'docket question answer --owner' takes the owner role on the caller's word, and the record stores no authenticated answerer. An agent that broke the standing rule (never pass --owner) could write an accept that merge approval and the lint-configuration commit hook would both trust. Today the only control is the rule.

## Question
What makes an owner action verifiable (window-only writes with a key the agents' shells cannot read, a signature, an OS-level check), and is it worth its cost? Research options and put the choice to the owner.

## Notes
- 2026-12-13 user: 2026-12-13: owner chose A (question docket-q-05daa6d7841d9180): guard Claude and pi against agent owner actions; records stay labelled unverified. Claude-hook guard: dotfiles dot-s3c; pi side with the skills coordinator.
