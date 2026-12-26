# Project settings other tools offer, and which ones docket needs

Ticket: docket-d6j.2. Map: docket-d6j. Read on 2026-12-24.

Sources are official documentation, linked beside each claim. Local facts come from this repo, and the file is named. "My reading" marks a judgment. Section 6 lists what I could not confirm.

## 1. Summary

1. Most of what these tools offer is about several people checking each other. With one owner, skip it.
2. The biggest gap is after the merge. Docket knows what merged, but a project has no setting for what is live, where, and which version was last good.
3. Undo needs a second half: after going back, automatic releases must pause, or the next merge puts the bad version back.
4. You need a "hold releases" switch with a reason and an end. Docket already has written rules that do this by hand.
5. A check has three results, not two: passed, failed and did not run. Several tools count "did not run" as a pass.
6. An emergency override should be a recorded action that ends by itself, not a setting someone must remember to turn back.
7. Cleanup needs a setting: 82 of the 84 ticket worktrees in this repo belong to closed tickets.
8. Release passwords and keys should reach only the release step, never an ordinary build.
9. When two rules match, the strictest should win. GitHub does this, and it needs no priority numbers.
10. I found no tool that documents a full "changed from template, reset to template" view. The mockups will have to combine parts from several.

## 2. Ranked list

"Already in scope" means round 1 covered the subject, and the entry says what the tools add to it.

### Needed here

**1. A record of what is live, separate from "merged".**
- What: each target (a machine, a staging site, a game folder) shows its current version, when it got there and the one before.
- Who: GitLab keeps [a full history of deployments per environment](https://docs.gitlab.com/ci/environments/deployments/). Linear says a Done status ["does not always mean delivered"](https://linear.app/docs/releases) and lets a ticket sit at "Merged" until its release completes.
- Here: docket is installed on several machines after a merge, and `docs/coordinator.md` keeps a ticket open by hand when you need to try the installed change. Docket has an install receipt for itself. I found no equivalent setting for other projects.
- Why this rank: undo, release approval and "what am I running?" all depend on it.

**2. Undo that stays undone.**
- What: return to the last good version, then pause automatic releases until a fix is named or you resume.
- Who: Vercel [turns off automatic promotion after a rollback](https://vercel.com/docs/instant-rollback). Argo CD's optional [rollback-aware sync](https://argo-cd.readthedocs.io/en/latest/user-guide/auto_sync/) skips the bad version and resumes only when a commit carries a resume code.
- Here: agents merge often. If you undo a bad docket install, the next unrelated merge would reinstall the fault.
- Why this rank: undo was in scope, but the pause was not named, and undo fails without it.

**3. Hold releases or merges.**
- What: a switch with a required reason, a scope, exceptions and an optional end time.
- Who: Mergify [freezes](https://docs.mergify.com/merge-protections/freeze) require a reason, can start now or later, and can let a labelled hotfix through. Argo CD [sync windows](https://argo-cd.readthedocs.io/en/latest/user-guide/sync_windows/) can block automatic releases while still allowing a manual one.
- Here, three cases exist as prose:
  - Approved merges are held while picture pull requests wait in the queue (`docs/coordinator.md`).
  - Addons must not be deployed during a raid or combat (the addon workspace's instructions).
  - Docket's window must not be closed in the middle of a write (`docs/coordinator.md`).
- The last two are conditions ("not while I'm using it"), not dates. A project should be able to name a "safe to release?" check.
- Parking a project is not the same. `docket help park` says it pauses new work and notices, while running builds and pull requests stay.

**4. What a check that did not run means.**
- What: each check is required or advisory, and separately says what happens if it is skipped, times out or its machine is offline.
- Who: HCP Terraform has [advisory and mandatory](https://developer.hashicorp.com/terraform/cloud-docs/workspaces/settings/run-tasks) tasks, and a mandatory one also fails on a timeout. GitLab policies have a [`fallback_behavior`](https://docs.gitlab.com/user/application_security/policies/merge_request_approval_policies/) that is closed by default.
- Here: Mac checks run on a Mac that may be asleep. `docket.toml` marks them advisory for the whole repo, which is one answer to two questions.
- Suggested default: required and did not run blocks. Advisory and did not run shows "not checked", never a pass.

**5. Emergency override.**
- What: skip one named rule, once, for one exact commit, with a written reason and a permanent record.
- Who: GitHub asks you to pick the environments, leave a comment and confirm before [bypassing release protections](https://docs.github.com/en/actions/how-tos/deploy/configure-and-manage-deployments/review-deployments). It also lists [bypasses beside passes and failures](https://docs.github.com/en/repositories/configuring-branches-and-merges-in-your-repository/managing-rulesets/managing-rulesets-for-a-repository). Its [personal budget overrides](https://docs.github.com/en/billing/concepts/budgets-and-alerts) can expire by themselves.
- Here: docket is broken on your desktop and the full check run is queued behind other builds. Without an override you would loosen the project and might forget to restore it.
- Limits: owner only, and never for the three locked protections from round 1.

**6. Approval by path or kind of change.** *(Already in scope)*
- Who: GitHub can require [reviewers for matching files](https://docs.github.com/en/repositories/configuring-branches-and-merges-in-your-repository/managing-rulesets/available-rules-for-rulesets), but not on repositories owned by a personal account. Mergify has [rules with an "if" part and a "must" part](https://docs.mergify.com/merge-protections/custom-rules).
- Here: `protected_paths`, one-way doors and visual changes already do this in separate places. A web app would add database migrations.
- Tools add: one list of "if this, then ask me" rows, with [the strictest matching rule winning](https://docs.github.com/en/repositories/configuring-branches-and-merges-in-your-repository/managing-rulesets/about-rulesets).

**7. One release at a time, newest wins.**
- What: releases to one target queue up, and an older one can't overwrite a newer one.
- Who: GitLab [resource groups and "prevent outdated deployment jobs"](https://docs.gitlab.com/ci/environments/deployment_safety/). Vercel [runs one promotion or rollback at a time](https://vercel.com/docs/deployments/promoting-a-deployment).
- Here: two merges minutes apart both install docket. If the older build finishes last, you run old code.
- This should be fixed behavior, not a setting.

**8. Which rules a running build is under.** *(Already in scope)*
- Who: Buildkite [stores a limit on each job when it is created](https://buildkite.com/docs/pipelines/configure/workflows/controlling-concurrency). For one setting, whether approval rules can be edited per merge request, GitLab [updates open merge requests when it tightens and leaves them alone when it loosens](https://docs.gitlab.com/user/project/merge_requests/approvals/settings/).
- Here: that is the timing you chose in round 1 for every setting. The tools add that the build must record the rules it started under, and the ticket must show them.

**9. Keys and passwords per step.**
- What: a named secret is available only to the steps that list it. The settings show its name and where it is set, never its value.
- Who: GitHub [holds environment secrets back until the release is approved](https://docs.github.com/en/actions/reference/workflows-and-actions/deployments-and-environments). Claude Code on the web keeps [network secrets outside the sandbox](https://code.claude.com/docs/en/claude-code-on-the-web).
- Here: a web app's deploy key should not be readable by every build agent working on that app.
- Limit: agents run under your own account, so a setting alone does not isolate a secret. GitHub gives the same warning for self-hosted machines on the page above. Until steps run separately, call it "which steps are given this", not protection.

**10. Cleanup.**
- What: how long to keep finished worktrees, failed builds, previews and old installed versions.
- Who: Vercel sets [separate periods for cancelled, failed, preview and production versions](https://vercel.com/docs/deployment-retention), always keeps some recent ones, and offers a recovery period.
- Here: `git worktree list` shows 84 worktrees tied to a ticket, and 82 of those tickets are closed. `builds/` has 564 entries. Disk is only 37% full, so the problem is clutter, not space.
- Always keep the current and last good version, unmerged work and records.

**11. History and restore for settings.** *(Already in scope)*
- Who: LaunchDarkly [restores version 3 as a new version 6](https://launchdarkly.com/docs/home/releases/version-restore), after showing the difference. Claude Code's managed settings also [save a restore as the newest version](https://code.claude.com/docs/en/server-managed-settings).
- Tools add: never rewrite history, and treat a restore as a normal change. Restoring a looser version must follow the looser-rule timing.

**12. Interrupt me, Inbox, or log only.** *(Already in scope)*
- Who: HCP Terraform has a ["Needs Attention"](https://developer.hashicorp.com/terraform/cloud-docs/workspaces/settings/notifications) event, separate from progress events. Linear [does not notify you of your own actions](https://linear.app/docs/notifications).
- Here: suggested defaults are to interrupt for a failed release, an undo or a decision that blocks work; to use the Inbox for automatic merges; and to log the rest.

### Maybe later

| Setting | Who does it | When it would matter here | Why not now |
| --- | --- | --- | --- |
| Try a rule without enforcing it | GitHub ["Evaluate"](https://docs.github.com/en/enterprise-cloud@latest/organizations/managing-organization-settings/managing-rulesets-for-repositories-in-your-organization), GitLab [warn mode](https://docs.gitlab.com/user/application_security/policies/merge_request_approval_policies/) | A new path rule that might catch every pull request | A preview against open and recent pull requests gives one owner most of this |
| Spending limit per project | Vercel [budgets](https://vercel.com/docs/spend-management), GitHub [budgets](https://docs.github.com/en/billing/concepts/budgets-and-alerts) | A prototype uses up the model allowance a live project needs; docket-e65 records builds stalled on usage limits | Needs reliable use per project first. The build limit per project is a rough substitute and belongs on this screen |
| Drift check on what is live | HCP Terraform [health assessments](https://developer.hashicorp.com/terraform/cloud-docs/workspaces/health) | An addon folder was edited by hand, so it no longer matches the release | Useful once item 1 exists |
| Automatic undo on failure | GitLab [Auto Rollback](https://docs.gitlab.com/ci/environments/), off by default | A bad docket install while you are away | Needs a check you trust. Start with "stop and tell me, with Undo ready" |
| Merge after a date | Mergify [`Merge-After`](https://docs.mergify.com/merge-protections/builtin) | An addon change that must wait for a game patch | A ticket hold can already wait for a date |
| Network limits for agents | Cursor [three access modes](https://cursor.com/docs/cloud-agent/settings) | A build reading untrusted web pages | A machine-level sandbox job, larger than project settings |
| Release notes from merged tickets | Linear [releases](https://linear.app/docs/releases) | Publishing an addon to other players | Add when a project has outside users |
| Release calendar | GitLab [freeze periods](https://docs.gitlab.com/user/project/releases/) | A web app with busy hours | Item 3 covers today's cases |

### Skip

| Setting | Why |
| --- | --- |
| Several approvers, "can't approve your own change", approver groups | There is one approver. Agents already can't approve |
| Signing in again to approve | Made for regulated teams; GitLab ties it to [a US regulation on electronic signatures](https://docs.gitlab.com/user/project/merge_requests/approvals/settings/) |
| Gradual rollout to a share of users | No project here is described as having enough users to measure |
| Fixed waiting time before release | It delays without checking anything. Hold and "safe to release?" are more precise |
| Merge queue | Already ruled out in `docs/specs/merge-strategy.md` |
| Free-form conditions language | Round 1 ruled out a free-form editor. Offer a short list of conditions |
| Templates that make steps read-only | Buildkite's [templates replace a pipeline's steps and lock them](https://buildkite.com/docs/pipelines/governance/templates). You chose editable templates |
| Several layers of inheritance | Organization, group and project layers serve many teams. Global default, then project, then a few machine exceptions is enough |

## 3. Templates, locks and previews: input for the mockups

| Need | Best example found | What to borrow |
| --- | --- | --- |
| Where a value comes from | HCP Terraform's execution mode lists ["Project Default" beside custom choices](https://developer.hashicorp.com/terraform/cloud-docs/workspaces/settings) | "From template: Personal" is a value you can pick, so going back is the same control |
| A value that is overridden | HCP Terraform [marks overwritten variables](https://developer.hashicorp.com/terraform/cloud-docs/variables) | Mark the row and show the template's value beside yours |
| Differing from the recommendation | LaunchDarkly [labels the recommended choice and explains the difference](https://launchdarkly.com/docs/home/releases/release-policies) without blocking (this feature is now deprecated) | One sentence on what the change means, not only a colored dot |
| A locked rule | GitLab [locks a project setting when the group sets it](https://docs.gitlab.com/user/project/merge_requests/approvals/settings/) | Show the control, its state, the reason and who set it. Do not hide it |
| Seeing a change first | LaunchDarkly restore: [difference, preview, then confirm](https://launchdarkly.com/docs/home/releases/version-restore) | Same order for every save |
| History | GitHub offers [Compare changes, Restore and Download](https://docs.github.com/en/enterprise-cloud@latest/organizations/managing-organization-settings/managing-rulesets-for-repositories-in-your-organization) per version | The first two, with who, when and why |
| Extra care for live targets | LaunchDarkly [marks an environment as critical](https://launchdarkly.com/docs/home/account/environment) and can ask you to type its name | A "live" mark on a target that turns on stronger defaults |

What docket's preview should add, because none of these pages describe it:

- Effect on real work, for example: "3 open pull requests will now need your Approve. 2 running builds keep the old rule."
- Whether the change is stricter or looser, and so when it starts.
- A mixed save split into its stricter and looser parts, since they start at different times.

**Open question for docket-d6j.7:** when a template itself changes, do projects follow? Buildkite applies a template edit to every pipeline using it. My suggestion is that untouched settings follow, after a preview listing the affected projects, and changed settings stay.

## 4. Traps these tools document

1. **A freeze that does not freeze.** GitLab's safety page says a freeze [blocks all deployments](https://docs.gitlab.com/ci/environments/deployment_safety/). Its setup page shows that it [sets a variable your job must check](https://docs.gitlab.com/user/project/releases/). Mergify warns that without a required check, [someone can still merge from GitHub](https://docs.mergify.com/merge-protections/freeze). A docket hold must be enforced by the same verdict the merge guard reads.
2. **Skipped counts as passed.** On GitHub a job skipped by a condition [reports success](https://docs.github.com/en/pull-requests/how-tos/merge-and-close-pull-requests/troubleshooting-required-status-checks), and a job skipped because an earlier one failed may not block. Vercel [skips a script check when no matching script exists](https://vercel.com/docs/deployment-checks).
3. **Skipped can also block forever.** On the same GitHub page, a required workflow skipped by a path filter stays pending. Turning off a docket stage must also remove anything that waits for its result.
4. **Going back restores code, not everything.** Vercel warns that a rollback uses [old configuration and does not pick up changed environment variables](https://vercel.com/docs/instant-rollback), and reminds you about databases and outside services.
5. **Cleanup can delete your undo.** On Vercel, a version removed by retention [can't be rolled back to](https://vercel.com/docs/instant-rollback). Age counts from creation, not from when it was replaced.
6. **Protection against old releases can block undo.** GitLab notes that rollback buttons [may be hidden or disabled](https://docs.gitlab.com/ci/environments/deployments/) when outdated releases are prevented. Undo must be its own action, not an old release run again.
7. **The rule applies only in the window.** LaunchDarkly's required comments are [not enforced for its API](https://launchdarkly.com/docs/home/releases/comments). Docket's command line and window need the same rule.
8. **The reason is lost.** GitLab's warn mode records that a bypass happened but [not the reason given](https://docs.gitlab.com/user/application_security/policies/merge_request_approval_policies/).
9. **Changing a limit strands waiting work.** Buildkite documents that raising a busy limit can [leave older queued jobs stuck](https://buildkite.com/docs/pipelines/configure/workflows/controlling-concurrency). HCP Terraform says changing how runs execute [makes already planned runs fail](https://developer.hashicorp.com/terraform/cloud-docs/workspaces/settings). Capacity settings should apply to waiting work too.
10. **Setting one value changes another.** In Argo CD, setting any manual sync default also [turns on deletion by default](https://argo-cd.readthedocs.io/en/latest/user-guide/auto_sync/). The preview must list every effective change, not only the edited row.
11. **A setting that can't be read.** Claude Code gives some keys a [stricter value when theirs is invalid](https://code.claude.com/docs/en/managed-settings). An unreadable docket setting should do the same, and say so.
12. **Spending limits lag.** Vercel [checks every few minutes](https://vercel.com/docs/spend-management), so use passes the limit before it stops, and raising the budget does not resume paused projects.
13. **Approved is not started.** In GitLab, approving a deployment [does not run it](https://docs.gitlab.com/ci/environments/deployment_approvals/). Docket should say which one the button does.

## 5. What this means for docket-d6j.5 (after-merge and releases)

These are options, not a decision.

**A. How much to model**

| Option | Fits | Trade-off |
| --- | --- | --- |
| A1. A list of steps after merge | Addons, prototypes | Smallest. It can't say what is live, so it can't support undo |
| A2. Targets: each has a release step, a check and an undo step | Docket on each machine, addons, simple web apps | Supports the record, undo and hold. More to fill in per project |
| A3. A path of targets, such as staging then production | Web apps | Covers everything, but is more than most projects need |

A2 grows into A3 by letting one target follow another. A1 does not grow into A2 without redoing its settings.

**B. What moves along the path**

| Option | Good | Bad |
| --- | --- | --- |
| B1. Merges between branches | Works with today's `release_branches`; familiar | Each step makes a new commit, so what you approved is not exactly what ships. Conflicts can appear at release time |
| B2. One commit moves from target to target | You approve exactly what was tested; fits "pinned to the checked commit" | A project whose host deploys from a branch needs an adapter |

Under B2, choose whether to rebuild for each target. Vercel supports both: [promoting a preview rebuilds it; promoting a staged production build does not](https://vercel.com/docs/deployments/promoting-a-deployment). Not rebuilding is safer but needs the built files kept.

**C. Who runs a step**

| Option | Good | Bad |
| --- | --- | --- |
| C1. The coordinator agent | Closest to today | Depends on an agent being awake and following written steps |
| C2. A fixed script that docket or the runner starts | Same result each time, easy to record | Needs a place to run on each machine, plus timeouts and a lock |
| C3. The project's own host or CI | Right for web apps that already have one | Docket only sees what the host reports |

A target could choose between C2 and C3. In each case docket records the start, the result and the version. For other machines, today's design has each machine fetch its own update (`docs/specs/bootstrap.md`), so "released" should mean the machine reported the version, not that docket asked for it.

**D. What undo means**

| Option | Good | Bad |
| --- | --- | --- |
| D1. Put the last good version back | Fast; the bad code stays on main to be fixed | Needs that version kept, and releases paused |
| D2. Merge a change that reverses it | Main matches what is live | Slow, goes through all checks, may conflict |
| D3. D1 now, then file a ticket for D2 or a fix | Fast, with a clear follow-up | Main and live differ for a while, so the screen must say so |

Some steps can't be undone, such as a database migration or a published addon version. A target needs an honest "can't be undone" choice. My reading is that such a step should ask for approval by default.

**E. Versions and tags.** Options are none (use the commit), a tag on each release, or a version number you choose. The commit is enough for local installs. Published addons need a number. Tag after the release passes its check; otherwise failed releases also get tags.

**F. When a ticket is finished.** Either at merge, as today, or when the change is live. Linear supports [a "Merged" stage before Done](https://linear.app/docs/releases). For docket itself, "live" is closer to what you mean. For a project with no targets, merge should still finish it.

**G. How it could look per kind of project**

| Project | Targets | Approval | Undo |
| --- | --- | --- | --- |
| Tool installed on your machines | Desktop, then each enrolled Mac | None after Approve on the pull request | Last good install, then pause |
| Music app prototype | None | None | None |
| Game addon copied to a folder | Game folder, with "safe to release?" | None | Copy the previous version back |
| Web app | Staging, then production | Before production | Last good version; migrations marked "can't be undone" |

**Fixed whatever you choose:** only the owner changes a path; one release per target at a time; stop at the first failure and leave later targets alone; record every release and undo; a hold blocks releases but not undo.

**Fit with work branches:** a work branch says where unfinished work collects, and a target says where finished work goes. Under B2 they are independent, and `release_branches` is needed only for hosts that deploy from a branch. Today's rule that agents never merge into a release branch can stay until a project turns a path on.

## 6. Not confirmed

- **GitLab freeze:** its two pages disagree (trap 1). I did not test which is right.
- **GitHub "Evaluate" and settings history:** I found the history steps in the Enterprise Cloud docs and not in the general version of the repository page. I did not confirm which plans include either one.
- **GitHub rule changes and open pull requests:** the docs say a new active ruleset applies immediately. I found no statement about pull requests that were already open or approved.
- **"Changed from template" view:** I did not find one documented in the pages I read. That does not prove none exists.
- **How the screens look:** section 3 is based on documentation text. I did not use the products or study their screenshots.
- **Cursor:** its settings page now calls the product "Grok Build". I relied only on what that page says.
- **Use per project:** I did not check whether docket or the build records can already report model use by project.
- **Docket's own rollback:** the updater design includes one (docket-2ht.2). A word search of `scripts/install.py` found no rollback or restore step for a manual install. I did not test either.
- **Plan limits:** several features cited here need paid plans. That matters only if you want to use the tool itself, not copy the idea.
