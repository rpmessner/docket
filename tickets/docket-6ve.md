---
id: docket-6ve
title: "docket's own help says pull requests are approved on the Pull requests screen, not by filing a question"
type: bug
status: closed
priority: 1
parent: null
blocked_by: []
related: []
supersedes: []
discovered_from: null
labels: []
created: 2026-12-13
closed: 2026-12-13
close_reason: "Help, skill text and README lead with the Pull requests screen and say not to file a question for a merge; facts verified against the window and store code."
---

Reported by the form-engine coordinator 2026-12-13 at the owner's request: it filed a confirm question with --pull for each of six pull requests, because 'docket --skill' (merge approval paragraph and its 'docket question new --pull ... --title Merge?' example) and the first example in 'docket question new --help' tell a coordinator to do that. The owner approves pull requests on the Pull requests screen; its Approve button records the answer itself.

## Acceptance
- [ ] 'docket --skill' leads merge approval with the screen: open the pull request and stop; the owner approves it on the Pull requests screen; state the exact notice the coordinator receives and the command to verify it before merging.
- [ ] It says plainly not to file a question for a merge, and that the Approve button satisfies the merge-approval hook.
- [ ] The Merge example leaves 'question new --help' and the skill text, or sits under a line limiting it to a repo where the screen is not in use.
- [ ] It says where 'what to try' goes now: the pull request body.
- [ ] README agrees.
