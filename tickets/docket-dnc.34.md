---
id: docket-dnc.34
title: "A repo docket cannot read is shown as unreadable, and a failed approval says why"
type: bug
status: open
priority: 2
parent: docket-dnc
blocked_by: []
related: []
supersedes: []
discovered_from: null
labels: []
created: 2026-12-13
closed: null
close_reason: null
---

## What happened
2026-12-13: form-engine's git config was flipped to core.bare = true by a test run from a commit hook. docket reported 'not inside a git checkout' on the command line, but the window kept showing the repo's pull request and, on Approve, said only 'approval not saved'. The owner asked whether the other coordinator was using docket wrong.

## Acceptance
- [ ] A configured repo that cannot be read (not a work tree, missing, unreadable tickets) is marked on its repo button and its screens say what is wrong and since when, instead of stale content
- [ ] A write that fails names the cause in the owner's terms on the control that failed
- [ ] The repo recovers in the window without a restart once it is readable again
