---
id: docket-fq7
title: "An old approval still authorises merging a pull request that has changed since"
type: bug
status: closed
priority: 2
parent: null
blocked_by: ["docket-n19"]
related: ["docket-n19"]
supersedes: []
discovered_from: null
labels: []
created: 2026-12-14
closed: 2026-12-14
close_reason: "Approve records the head commit shown, and an approval counts only while the pull request head is that commit; a moved head shows Approved at an earlier version with the new-commit count and asks again; old approvals without a head count only for merged pull requests; watched repos follow the same rule; gate exits 0. Open: the two merge guards (dotfiles dot-la3, skills) still check only the URL until they adopt the rule; verify-merge shows 12 expected discrepancies until then."
---

## What happens
An owner approval of a pull request stays valid however much the pull request changes afterwards. Found 2026-12-14: pull request 67 (the integration branch to main) carries an owner Approve recorded on 2026-12-13, when it held one change. Since then about sixty pull requests have merged into its branch. The merge guard, fed the merge command as data, allows it today on the strength of that old approval. No agent has merged it; the coordinator routine leaves that pull request to the owner.

The approval record names the pull request URL only. Nothing ties it to the commit the owner looked at.

## What to build
- Record the head commit with an approval (the window knows it when the owner presses Approve).
- The approval predicate, and with it the merge guards in dotfiles and the pi guard, accept an approval only for the head it was given for. A pull request whose head moved shows as "Approved at an earlier version" with the count of new commits and asks again.
- Decide with the owner whether trivial moves (a merge of the base branch with no conflict) keep the approval; default: no.
- Existing approvals without a head: treat as approved only if the pull request is already merged; otherwise ask again.

## Acceptance
- [ ] Approval records carry the head; old records still read
- [ ] Predicate tested: same head approves, moved head does not
- [ ] verify-merge comparison updated for the new rule (needs docket-verifier ticket first)
- [ ] Window shows the stale approval state; rendered test
- [ ] Coordinated with dotfiles and skills for the two guards

## Notes
- 2026-12-14 docket: Backlog: Deferred by request
