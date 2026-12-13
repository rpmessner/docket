---
id: docket-dnc.36
title: "Pull requests screen links to the repo's host; GitHub sits behind a forge seam"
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
close_reason: "Merged in pull request 61, approved by the owner in the window."
---

## What to build
Owner, 2026-12-13: "we should have a persistent link to the github remote (or whatever the git hosting solution happens to be, we'll have github be our only integration for the time being - if we need to do work to add an adapter pattern or something similar we can do that now) on the PRs page".

## Acceptance
- [ ] The Pull requests screen always shows, for the selected repo, a link to it on its host (owner/name) and to its pull requests page there, whether or not any pull request is open, and while loading or after a failed read
- [ ] The link comes from the checkout's git remote, with no network call; ssh and https remote forms both resolve
- [ ] Everything host-specific (reading pull requests and their state, fetching images, recognising a pull request URL, building web links) sits behind one forge interface with GitHub as the only implementation; the rest of the window names no GitHub API or URL shape
- [ ] A repo with no remote, or a host with no implementation, says so on the screen instead of an error or an empty list
- [ ] The merge-approval hook and existing question files keep working unchanged
- [ ] The owner clicks the link from the Pull requests screen and lands on the repo's pull requests page
