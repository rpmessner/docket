---
id: docket-dnc.30.2
title: "Pull requests view: what is waiting on Ryan, with assent"
type: task
status: closed
priority: 2
parent: docket-dnc.30
blocked_by: []
related: []
supersedes: []
discovered_from: null
labels: []
created: 2026-12-13
closed: 2026-12-13
close_reason: "Merged in pull request 48; Ryan approved dotfiles 25 and docket 48 from the screen and the coordinator merged them under the merge rule. Follow-ups: .30.5 (done), docket-dnc.30.9, .30.8."
---

## What to build
A read-only view of open pull requests for each configured repo, read from GitHub through `gh` (GitHub stays the source of truth; docket stores nothing but Ryan's assent). Shows title, branch, age, whether it can merge (conflicts, checks), and a link. Assent records an accepted confirm question whose evidence is the pull request URL (the form the merge-approval hook already checks) and notifies the coordinator, who merges. A count badge like the Questions one.

## Acceptance
- [ ] A Pull requests screen lists open pull requests per repo, oldest first, conflicts flagged
- [ ] Works with no network or no gh login: says so, never blocks the window
- [ ] Approve on a row records the accepted confirm question for that URL and the coordinator terminal is notified
- [ ] Opening a row goes to GitHub in the browser
- [ ] A badge shows how many are waiting, per repo
- [ ] Ryan approves one from the window and the coordinator merges it
