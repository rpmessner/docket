---
id: docket-iwj
title: "Pull requests tab can watch a repo that has no docket tickets"
type: feature
status: closed
priority: 3
parent: null
blocked_by: []
related: []
supersedes: []
discovered_from: null
labels: []
created: 2026-12-13
closed: 2026-12-13
close_reason: "A watch list in config shows repos without tickets on the Pull requests tab only; approvals are recorded under the docket data folder, never in the watched repo, and verified with docket pull show; tests and gate pass. Chosen by the owner in docket-q-512fbc46dc65747f."
---

Repos outside docket's config (GW2, We Go Next) have pull requests the owner must approve, and they cannot appear on the Pull requests tab. Whether to build this is the owner's choice (question attached).

## Acceptance
- [ ] A config entry marks a repo as watched for pull requests only: no tickets folder needed, no ticket views, no unreadable-repo warning.
- [ ] Its open pull requests appear on the Pull requests tab with Approve, recorded where the owner can audit it (decide where, since the repo has no questions folder).
- [ ] The approval notice goes to a coordinator named for that repo in config, or nowhere.
