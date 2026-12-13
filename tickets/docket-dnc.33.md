---
id: docket-dnc.33
title: "Approval of a pull request should not need a placeholder ticket"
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
closed: 2026-12-13
close_reason: "Merged in pull request 59; the owner approved that pull request with one click, recorded as a pull question with no ticket."
---

## What happened
2026-12-13: skills pull request 18 added its own new top-level ticket (sk-bmf). Approving it in the window used the 'New ticket for this pull request' fallback, which created sk-j48 only to hold the approval; after the merge both existed and one was closed as a duplicate. A confirm question must name a ticket in the checkout, and a ticket that arrives with the pull request is not there yet.

## Options to decide
- A confirm question may concern a pull request URL alone (ticket optional for that kind): a question-format change
- Or the approval is recorded against the id the pull request adds, and check accepts a question whose ticket is absent only while that pull request is open
- Or keep the fallback and have docket close the placeholder when the pull request merges

## Acceptance
- [ ] Approving a pull request that brings its own new top-level ticket leaves no duplicate ticket behind
- [ ] The merge-approval hook still finds the approval by pull request URL

## Notes
- 2026-12-13 user: Decision (question docket-q-ecde89b7f9e9e33d, 2026-12-13): a merge approval concerns the pull request itself; no ticket needed for that kind of question.
