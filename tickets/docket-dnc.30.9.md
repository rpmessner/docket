---
id: docket-dnc.30.9
title: "Approve finds the pull request's ticket; one new-ticket fallback replaces the epic list"
type: bug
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
close_reason: "Merged in pull request 52; Ryan approved that pull request from the window in one click, recorded on docket-dnc.30.9 (question docket-q-57150b2ce7a5ed4d)."
---

## What happened
Ryan, 2026-12-13, approving skills pull request 17 (branch docs/pr-screenshots; its ticket sk-0x2 was named in the description and added in the diff): the prompt offered the repo's open epics, none fit. "It seems like a persistent problem, I'm not sure how we can even have PRs if they're not associated with a ticket already?" Every pull request that day had a ticket; docket looked only at the branch name.

## Acceptance
- [ ] The ticket is inferred, in order, from: branch name, ticket ids in the title, ids in the description, ticket files the pull request adds or changes. Only open tickets of that repo count
- [ ] One unambiguous ticket: Approve is one click and the row shows which ticket it will use
- [ ] Several candidates: the prompt lists only those candidates
- [ ] None: the prompt offers "New ticket for this pull request" (created in that repo, titled from the pull request, with its URL) and Cancel; the list of epics is gone
- [ ] A closed ticket is never used silently
- [ ] Ryan approves a pull request whose branch names no ticket, in one click or with the new-ticket fallback
