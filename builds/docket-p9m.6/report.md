# docket-p9m.6: GitHub merge-ordering features for personal-account public repos

Researched 2026-12-19. Docs text was read from the `github/docs` source (`main`), which is what docs.github.com renders, and from cli.github.com, the GitHub changelog, `gh` 2.106.0 (2026-11-25) and the `cli/cli` source. The GitHub GraphQL schema was read by introspection the same day. `rpmessner/docket` reports `owner.type: User`, `private: false`, `allow_update_branch: false` and `allow_auto_merge: false`.

## 1. Merge queue

- **Not available for personal-account repos.** The docs say: "Pull request merge queues are available in any public repository owned by an organization, or in private repositories owned by organizations using GitHub Enterprise Cloud." ([gated-features/merge-queue.md](https://github.com/github/docs/blob/main/data/reusables/gated-features/merge-queue.md), last changed 2025-01-29.) The GA changelog from 2023-07-12 draws the same line ([changelog](https://github.blog/changelog/2023-07-12-pull-request-merge-queue-is-now-generally-available/)). I found no changelog entry that extends it to user-owned repos. The only way to get it would be moving the repos to a (free) organization.
- **Behaviour.** Merges happen in FIFO order. Each queued PR gets a temporary `gh-readonly-queue/{base}/…` branch. That branch contains the latest base, the PRs ahead of it in the queue, and the PR itself. When the required checks pass on that branch, GitHub merges it into the base. If a group fails CI or conflicts with the base, its PR is removed and the groups behind it are rebuilt without it. The PR's own head branch is not changed. ([managing-a-merge-queue](https://docs.github.com/en/repositories/configuring-branches-and-merges-in-your-repository/configuring-pull-request-merges/managing-a-merge-queue))
- **Required checks.** CI must trigger on the `merge_group` event (or on pushes to `gh-readonly-queue/*`). Without that, the required checks never report and the merge fails.
- **Settings:** merge method (merge, rebase or squash; this overrides the method the caller asks for), build concurrency (1–100), minimum and maximum group size, wait time, "only merge non-failing PRs", and a status-check timeout. You can require the queue through classic protection ("Require merge queue") or through a repository ruleset rule. The ruleset rule went GA in July 2024 ([changelog 2024-07-31](https://github.blog/changelog/2024-07-31-repository-updates-july-31st-2024/)). Branch-protection patterns that use wildcards can't require it.
- **The docs say it replaces strict mode.** It "provides the same benefits as the **Require branches to be up to date before merging** branch protection, but does not require a pull request author to update their pull request branch."
- **CLI/API:**
  - `gh pr merge N` adds the PR to the queue, or turns on auto-merge if checks are still pending. `--admin` bypasses the queue.
  - In the `cli/cli` source, when a queue is required, `gh` calls `enablePullRequestAutoMerge` and passes `--match-head-commit` as `expectedHeadOid`. The `--merge` method is ignored and `gh` prints a warning.
  - GraphQL `enqueuePullRequest(pullRequestId, expectedHeadOid, jump)` adds a PR only if it can join immediately.
  - Removing a PR from the queue or viewing the queue is web-only according to the docs ([merging with a merge queue](https://docs.github.com/en/pull-requests/how-tos/merge-and-close-pull-requests/merging-a-pull-request-with-a-merge-queue)).
- **Unconfirmed:** whether pushing to a queued PR's head removes it from the queue. The docs list only these removal reasons: CI failure, timeout, user removal, and unresolved protection failure.

## 2. "Require branches to be up to date before merging" (strict status checks)

- **Availability.** Protected branches and rulesets are both available on public repos under GitHub Free for personal accounts ([gated-features/protected-branches.md](https://github.com/github/docs/blob/main/data/reusables/gated-features/protected-branches.md)).
- **Behaviour.** This is the "Strict" mode of required status checks: "The branch **must** be up to date with the base branch before merging." It is the default once required checks are turned on, and it means "you'll need to bring the head branch up to date after other collaborators update the target branch." In "Loose" mode the PR doesn't need to be up to date ([about-protected-branches](https://docs.github.com/en/repositories/configuring-branches-and-merges-in-your-repository/managing-protected-branches/about-protected-branches)).
- **It only works with required status checks.** Strict mode is a property of required status checks, so it does nothing unless status checks are required.
- **Bypass lists.** In classic protection, "Actors may only be added to bypass lists when the repository belongs to an organization." Admins bypass by default unless "Do not allow bypassing" is set.
- **API:**
  - Classic protection: `GET/PUT /repos/{o}/{r}/branches/{b}/protection`, with `required_status_checks.strict`.
  - Rulesets: the `required_status_checks` rule's `strict_required_status_checks_policy`.
  - `gh` has no command for editing classic protection; use `gh api`.

## 3. "Update branch" button and updating PR branches

- **Behaviour.** The button updates the PR's head branch on the server, either by merging the base into it ("Update branch") or by rebasing ("Update with rebase"). It is offered only when there are no conflicts and the head branch is behind the base. If the head branch is itself protected, the button may not be available ([keeping your PR in sync](https://docs.github.com/en/pull-requests/how-tos/create-pull-requests/keeping-your-pull-request-in-sync-with-the-base-branch)).
- **When it shows.** Without the repo setting "Always suggest updating pull request branches" (`allow_update_branch`, currently `false` on docket), the button appears only when the base branch requires branches to be up to date ([managing suggestions](https://docs.github.com/en/repositories/configuring-branches-and-merges-in-your-repository/configuring-pull-request-merges/managing-suggestions-to-update-pull-request-branches)).
- **No auto-update.** GitHub has no built-in setting that updates PR branches automatically. Auto-merge doesn't update branches either. Only the merge queue avoids the update. I found no docs feature for automatic updates (unconfirmed absence).
- **Every update changes the head SHA.** A merge update adds a new merge commit, so the PR gets a new head SHA. A rebase update rewrites every commit in the PR. The docs list "clicks **Update branch**" as an event that makes an approval stale when stale-dismissal is on.
- **CLI/API:**
  - `gh pr update-branch N [--rebase]`: merge is the default.
  - REST `PUT /repos/{o}/{r}/pulls/{n}/update-branch` takes `expected_head_sha` and returns 422 if it doesn't match. This endpoint only merges ([REST pulls](https://docs.github.com/en/rest/pulls/pulls#update-a-pull-request-branch)).
  - GraphQL `updatePullRequestBranch(pullRequestId, expectedHeadOid, updateMethod: MERGE|REBASE)`.

## 4. Repository rulesets vs classic branch protection

- **Availability.** Rulesets are available "in public repositories with GitHub Free" (Free for users and for orgs) ([gated-features/repo-rules.md](https://github.com/github/docs/blob/main/data/reusables/gated-features/repo-rules.md)).
- **How they differ** ([about-rulesets](https://docs.github.com/en/repositories/configuring-branches-and-merges-in-your-repository/managing-rulesets/about-rulesets)):
  - Several rulesets can apply to one branch, and the most restrictive version of each rule wins. Rulesets also layer with any classic rule on the same branch.
  - A ruleset can be switched between active and evaluate without deleting it.
  - Anyone with read access can see the active rulesets.
  - Rulesets can require a specific merge type.
  - Rulesets have named bypass actors.
- **Rule set is mostly the same.** Rulesets offer the same strict/loose status checks, stale-approval dismissal and "Require merge queue". The merge-queue rule is still subject to the organization-only gate above. Rulesets add nothing that changes merge ordering.
- **Unconfirmed:** which bypass actors a personal repo can name in a ruleset. The docs mention repository-admin roles, teams and apps, and teams don't exist on personal accounts.
- **CLI/API:**
  - `gh ruleset list|view|check <branch>` is read-only.
  - Writing rulesets: REST `/repos/{o}/{r}/rulesets` (CRUD) via `gh api`, and `GET /repos/{o}/{r}/rules/branches/{b}` for the rules that apply to a branch.

## Aside: stacked pull requests (dependent PRs, not siblings)

- **Status.** GA 2026-10-06 "on all github.com plans" ([changelog](https://github.blog/changelog/2026-10-06-stacked-pull-requests-generally-available)). The changelog doesn't say whether that includes personal accounts (unconfirmed).
- **Behaviour.** After the bottom PR merges, GitHub rebases the upper PRs. It does this with "replacement commits", which give them new head SHAs. A whole stack goes through the merge queue as one merge group. The REST and GraphQL APIs expose stack data, and the `gh stack` extension manages stacks ([about stacked PRs](https://docs.github.com/en/pull-requests/get-started/about-stacked-prs)).
- **Fit.** This only helps PRs that really depend on each other. It doesn't help sibling PRs that branch off the same work branch.

## Implications for head-pinned approval

1. **Merge queue is the only GitHub feature that removes the update rounds, and personal repos can't use it.** In an org it keeps the approved head SHA unchanged: the merge-group commit is built server-side. `gh pr merge N --match-head-commit SHA` would still pin the head, because it reaches `enablePullRequestAutoMerge` with `expectedHeadOid`. Two things would change for the guard:
   - "Merge" would mean "enqueue". The actual merge then happens later, done by `github-merge-queue[bot]`.
   - `--merge` is ignored; the queue's own setting picks the method.

   A sibling PR that really conflicts still drops out of the queue, needs a hand-made resolution commit, and then needs fresh approval. Getting the queue means moving docket, skills and dotfiles to an organization.
2. **Strict up-to-date mode makes the problem worse.** Every sibling merge would force every other open PR to update, which gives each a new head SHA and so a new approval. Leave it off. The current flow (merge commits into the work branch) already merges an approved head into whatever the base is at merge time. A stale PR that doesn't conflict needs no new round unless something else requires one. Worth checking: whether any of the three repos has strict required checks turned on (`gh ruleset check <work-branch>`; `gh api repos/O/R/branches/B/protection`).
3. **Update branch (button, `gh pr update-branch`, REST/GraphQL) automates the "merge the new tip in" step**, with optimistic locking through `expected_head_sha`/`expectedHeadOid`. It only works when there are no conflicts, and it always makes a new head SHA. The current guard would therefore always need fresh approval afterwards. One way around this, which is a docket design choice and not something GitHub offers: treat a merge-method update as approval-preserving when the new head's first parent is the approved SHA, its second parent is a commit on the base branch, and there is no conflict resolution. Rebase updates rewrite every commit and can't be traced back that way.
4. **Rulesets vs classic protection makes no difference to ordering.** Rulesets are available on personal public repos and are the more flexible container. Only their merge-queue rule would matter, and it has the same organization-only gate.
5. **Conclusion.** On personal repos, no GitHub feature replaces hand-kept merge ordering. The workable options are (a) keep stale PRs that don't conflict as they are and skip their update round, as long as strict mode stays off; (b) automate clean updates with `update-branch` plus an approval rule in docket that preserves approval for a provable base-merge; (c) move the repos to an organization to get the merge queue.
