---
id: docket-u03
title: "docket question new refuses a question that asks to merge or approve a pull request"
type: bug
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
close_reason: "question new refuses --pull and any question that pairs a GitHub pull request URL with merge, approve, land or ship wording; the planted case is refused and the must-pass cases pass; gate passes."
---

Owner, 2026-12-13, on a confirm question filed for a GW2 pull request (a repo outside docket's config): 'there's a whole separate tab for pull requests, you shouldn't be asking questions for pull requests'. The help text already says so for --pull; nothing stops the same question without --pull.

## Acceptance
- [ ] 'docket question new' refuses when the question asks to merge or approve a GitHub pull request: a pull request URL in title, ask or evidence together with merge or approve wording in the title or ask. The message points to the Pull requests tab, to approval in chat for a repo outside the config, or to adding the repo.
- [ ] Planted case refused: --kind confirm --title 'Merge GW2 pull request 1?' --evidence https://github.com/rpmessner/GW2AccountInfo/pull/1
- [ ] Still accepted: a choice question about how to publish a fix that cites a pull request as evidence; any question with no pull request URL.
- [ ] The window's own Approve button path (which records the approval) is unaffected.
- [ ] Help text and docket --skill updated.
