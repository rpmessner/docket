---
id: docket-1ph.7
title: "The single Needs you tab is not what the owner wanted"
type: bug
status: closed
priority: 0
parent: docket-1ph
blocked_by: []
related: []
supersedes: []
discovered_from: null
labels: ["design"]
created: 2026-12-20
closed: 2026-12-20
close_reason: "Superseded by docket-1ph.8: the owner kept the Needs you tab for now and asked for a ground-up rethink of the right-hand panel. Undo pull request 461 closed unmerged."
stage: "prepare"
---

## For you
The decisions tabs go back to something you recognise, instead of one Needs you tab holding questions, steps, pull requests, approvals and messages together.

## How to check
Owner, 2026-12-20, after pull request 451 (docket-d9w) merged: "we just have one needs you tab and EVERYTHING is shoved inside that, this is not what I wanted at all". His original ask on 2026-12-19 was to merge only Inbox and Work approvals. docket-q-87b607c851f2ba9b offered that as option A; he picked B (one tab for everything) on the chat recommendation, and docket-q-0921b3b7952c1a92 picked the Needs you layout from pictures with made-up data. The direction is an open owner decision asked on this ticket; do not build before it is answered. Whatever is chosen, every action from the old tabs still works and the needs-you counts stay correct.

## Visual change
Yes

## Notes
- 2026-12-20 docket: Backlog: Deferred by request
- 2026-12-20 user: Owner, 2026-12-20: "this should be prioritized to remedy NOW, it ruins the entire interface". Instruction for the coordinator: treat as priority 0 and take it out of Backlog on his words. docket-chat staged the undo: branch fix/docket-1ph.7-undo-needs-you (worktree ../docket-1ph.7-undo-needs-you), commit bda2d60b reverts the window code of pull request 451 only; crates are identical to 0bf78d23. Records from 451 kept. Whether to then combine only Inbox and Work approvals is still docket-q-e1f97ff75b8895c3.
- 2026-12-20 user: Owner, 2026-12-20: he is fine with the current tab for the time being; no interim undo. Pull request 461 and docket-q-521d52135506b980 are not wanted. The remedy is the redesign in docket-1ph.8.
