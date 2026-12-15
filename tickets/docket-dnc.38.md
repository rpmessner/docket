---
id: docket-dnc.38
title: "The window's own records reach git: Go marks and answers are not left as uncommitted edits"
type: task
status: closed
priority: 2
parent: docket-dnc
blocked_by: []
related: []
supersedes: []
discovered_from: null
labels: []
created: 2026-12-13
closed: 2026-12-14
close_reason: "Questions and owner steps live in the clone store beside Go and holds; old in-tree records still read; copy-records; gate exit 0 on the merged branch. Ticket status edits from the window still touch tracked files (follow-up)."
---

## Problem
A Go mark set in the window is written into the main checkout's ticket file and left uncommitted; answers create untracked question files. They reach git only when a coordinator copies them into a branch, they block fast-forward syncs, and a mark can be lost when the merged ticket replaces the edited one (happened to docket-dnc.12 on 2026-12-13).

## Acceptance
- [ ] A decision on where owner records live (committed by the window on a records branch or in place, or kept outside the tracked tree and joined at read time), written into the spec with the trade-offs
- [ ] After it: setting Go or answering leaves the main checkout clean for a fast-forward, and nothing the owner recorded is lost by a merge
- [ ] Coordinators no longer copy question files into feature branches by hand
