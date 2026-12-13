---
id: docket-dnc.34
title: "A repo docket cannot read is shown as unreadable, and a failed approval says why"
type: bug
status: closed
priority: 2
parent: docket-dnc
blocked_by: []
related: []
supersedes: []
discovered_from: null
labels: []
created: 2026-12-13
closed: 2026-12-13
close_reason: "Unreadable checkouts are marked on the repo button and explained on every screen; failed Approve, answer, Go and build limit writes say why; recovers without a restart. Gate passes after merging main."
---

## What happened
2026-12-13: form-engine's git config was flipped to core.bare = true by a test run from a commit hook. docket reported 'not inside a git checkout' on the command line, but the window kept showing the repo's pull request and, on Approve, said only 'approval not saved'. The owner asked whether the other coordinator was using docket wrong.

## Acceptance
- [ ] A configured repo that cannot be read (not a work tree, missing, unreadable tickets) is marked on its repo button and its screens say what is wrong and since when, instead of stale content
- [ ] A write that fails names the cause in the owner's terms on the control that failed
- [ ] The repo recovers in the window without a restart once it is readable again
