---
id: docket-sh3.3
title: "Agents push and open pull requests but cannot merge"
type: task
status: closed
priority: 2
parent: docket-sh3
blocked_by: ["docket-sh3.1","docket-sh3.2"]
related: []
supersedes: []
discovered_from: null
labels: []
created: 2026-12-18
closed: 2026-12-19
close_reason: "out of scope: owner parked signed far approval 2026-12-19 (via docket-chat): 'I don't think I really need to be able to actually say merge from them, I can always just go to the gh console and merge there from any machine, all I really need is a link to it.' Replaced by docket-ocg. Agent user and agent GitHub account kept."
---

## For you
Agents use their own GitHub token that can push branches and open pull requests; only the owner token can merge, and branch protection on the integration branches enforces it. Spec: docs/specs/rule-1.md on spec/docket-sh3-rule-1 (approved, docket-q-522a3ac0a7ecd1d7).
## Why now
Owner approved the rule 1 spec for docket-sh3; this is one step in its order.
## Touches
GitHub tokens and branch protection (owner actions, asked first), gh auth for the agent user, the merge routine.
## Leaves alone
The merge guard rules.
## How to check
gh pr merge from an agent shell fails for lack of permission; the owner merge routine still works.
## Risk or cost
Medium: a wrong setting blocks merges or lets agents merge.
## Visual change
No

## Notes
- 2026-12-19 user: 2026-12-19 owner (docket-q-e457f7979a403509): A, a machine user plus a required approving review. Order: (1) owner creates the machine account, invites it with Write, logs the agent user into gh with its token; (2) a build switches agent pushes and pull requests to that account and makes the owner's merge routine submit an approving review before merging; (3) only then branch protection (one approving review on main and the integration branch), shown to the owner first. Protection before (2) would block every merge: the owner can't approve their own pull requests.
- 2026-12-19 user: 2026-12-19 coordinator: the owner set up the agent GitHub account rpmessneragents (Write on rpmessner/docket); the agent user's gh is logged in with git protocol ssh. Its first token had every scope; step docket-s-0b2d39c45f04a107 replaces it with repo only. The build also needs an SSH key for the agent user registered to that account, or gh's https protocol. Depends on docket-sh3.2.
- 2026-12-19 user: 2026-12-19 owner step docket-s-0b2d39c45f04a107: agent token replaced; gh's interactive login required scopes repo, read:org and admin:public_key, so those three are what it has. The agent user's SSH key (titled 'agents github') is uploaded to rpmessneragents and gh uses git protocol ssh. gh stores the credentials in plain text in the agent user's gh config; that file is agent-owned, so the owner-records separation (sh3.2/sh3.7) is what keeps it apart.
- 2026-12-19 user: 2026-12-19 issue-chat: step docket-s-bf3a9c3b83f4e948's command does not work. The owner ran 'sudo loginctl terminate-user agent' and got 'User ID 954 is not logged in or lingering': sudo -iu makes no logind session. No agent shell remains, but pgrep -u agent still lists six processes: three dbus-daemon and gnome-keyring-daemon pairs started 01:18, 01:20 and 01:24, one per gh auth login run. The step stays open; 'sudo pkill -u agent' is the command that would end them.
