# Merge strategy: where work lands and when it merges

Ticket: docket-p9m (wayfinder map). Owner answers: docket-p9m.1 to docket-p9m.5, recorded in their Notes (docket-q-2537d11489b002c6, docket-q-a9269db7905f008e). Research: docket-p9m.6 (GitHub features), docket-p9m.7 (friction numbers). Fixed input: skills' merge-types spec (`docs/specs/merge-types.md` in skills). Design pack: [merge-strategy.design.md](merge-strategy.design.md).

## Goal

Every docket-tracked repo lands work on main through merge-commit pull requests; a non-main work branch exists only for an epic that must not reach main half-done and is flagged when it ends or drifts; a clean merge of the new tip keeps the owner's approval; and merge order is a ticket dependency the merge verdict enforces.

## Why

Docket's work branch `feat/docket-dnc.37.3-split-desk` stayed the target five days after its epic closed, and main fell 1,544 commits behind. In the week 12-12 to 12-19, docket had 26 conflict send-backs, 68% of merged pull requests needed a tip merge, 18 pull requests were approved more than once (51.7 h from first Approve to merge), 12 build rounds did nothing but merge the tip or retake pictures, and merge order across repos was kept with hand-made holds (docket-p9m.7). GitHub offers nothing that fixes this on personal-account repos: merge queue needs an organization, and every branch update makes a new head (docket-p9m.6).

Success: work reaches main the day it merges; the owner approves a change once unless its content really changed; no build round exists only to merge the tip; nobody files a hold to order merges.

## Non-goals

- Who approves per project type. Skills' merge-types spec decides it; this spec only adds verdict rules beside its reasons.
- Release flows. A repo may promote one branch to another by hand on GitHub (for example staging to production in a work project); docket declares those branches and stays out of their merges.
- GitHub merge queue, "require branches to be up to date", auto-update or auto-merge (`--auto`). Moving repos to an organization.
- Squash or rebase merges, for any pull request.
- Stacked pull requests.
- Changing how a build resolves a real conflict.
- Anti-goals: an approval that survives a change the owner has not seen; a merge that skips an open blocker; a work branch that outlives its epic without a warning. Any of these is a failure even if the rest works.

## Decisions

1. (owner) Work lands on main (the repo's default branch) by default, in every docket-tracked repo. A non-main work branch is only for a change that must not reach main half-done. It is named for its epic and records its end condition in `docket.toml`.
2. (owner) Release flows are allowed, declared per repo, and docket stays out of their merges.
3. (owner) Merge commits for every pull request, records included.
4. (owner) When the epic closes or the end condition is met, `docket check` warns and the coordinator opens the pull request into main the same day. `docket check` also warns when any work branch is 3 days behind main.
5. (owner) A pull request that is only behind main (no conflict) merges as it is: no tip merge, no round, no new approval.
6. (owner) On conflict, the coordinator merges the new tip in without a build round. Approval carries over only when the new head's first parent is the approved head, its second parent is the base tip, and the merge introduces no other changes; docket's verdict checks this. A real conflict goes back to the build and needs fresh approval.
7. (owner) Pictures are retaken only when a visual change's files changed in the merge.
8. (owner) Merge order is a ticket dependency (`docket dep add`), across repos too. The merge verdict refuses a pull request whose ticket has an open blocker. No hand-made holds for merge order.
9. (agent call, flagged for the owner) **"No other changes", precisely.** Let A be a head the owner approved and H the pull request's current head. H carries A's approval when every commit on H's first-parent chain back to A is a **clean tip merge**: a commit with exactly two parents, whose first parent is the previous commit on the chain, whose second parent is on the first-parent line of the pull request's base branch (it was once the base tip), and whose tree equals the tree git's default three-way merge of those two parents produces with no conflict. So: no conflict resolved by hand, no extra edit, no extra commit, no rebase. A chain of several clean tip merges carries; one other commit stops it. Docket computes the merge from local objects and the cached base ref without fetching. For a clean candidate, it reads the exact base branch tip from GitHub once and checks every second parent against that tip's first-parent line. A readable line that omits a second parent yields `stale`. If Docket cannot read the GitHub ref or its local history, the verdict is `unavailable`.
10. (agent call) Conflicts confined to `tickets/` or `builds/` count as real conflicts under decision 9. Letting the coordinator resolve record files without losing approval is a possible later rule, not this spec.
11. (agent call) The coordinator reruns the repo's gate at the merged head before pushing a tip merge, as publish already does when the base moves. A gate failure there is a real conflict: back to the build.
12. (agent call) Pictures (decision 7). A tip merge needs new pictures when the ticket is marked visual and the merge changed a path the pull request itself changes (paths changed from A to H, intersected with paths changed from the merge base to A). Then the build retakes them, the head changes in a way decision 9 does not carry, and the owner approves again. Otherwise the pictures taken at A stand. The verdict refuses to carry approval in that case, so the rule does not depend on the coordinator remembering it.
13. (agent call) **One seam.** All new rules live in docket's merge verdict and reach every guard through `docket pull show`, as merge-types decision 8 requires. New reasons, each `approved: true` only where marked:
    - `approval_carried` (approved): the owner's Approve at an earlier head, carried by decision 9. Adds `approved_head` (A); `approved_at` is A's approval time.
    - `blocked` (not approved): the pull request's ticket has an open blocker. Adds `blockers`, the open blocker IDs.
    - `release_branch` (not approved): the target is a declared release branch.
    The JSON version stays 1. The two new fields appear only with their reason. Guards and close-out that check the key set or the reason list keep refusing what they do not know until they learn these reasons in the same change set.
14. (agent call) Verdict order, composed with merge-types:

    | Step | Check | Result if it holds |
    | --- | --- | --- |
    | 1 | Today's refusals: open, readable, recorded and on target for a work-branch project, linked Rule 5 | that refusal |
    | 2 | + Target is a declared release branch | `release_branch` |
    | 3 | Owner Approve at the current head | `owner_approved` (then step 6) |
    | 4 | + Owner Approve at an earlier head, carried by decisions 9 and 12 | `approval_carried` (then step 6) |
    | 5 | For a project that follows its settings (docket-n0r.3): the stricter of the build's rule copy and the saved Approve setting, applied to this pull request; otherwise merge-types' type rules. Then records only (unchanged) | `settings_allowed`, `type_personal`, `type_prototyping`, `records_only` |
    | 6 | + The ticket named in the head branch has an open blocker; applies to steps 3 to 5 except `records_only` | `blocked` |
    | 7 | none of the above | `missing` or `stale`, as today |

    Owner Approve does not override an open blocker; to merge first, the owner removes the dependency. A carried approval counts as owner Approve for merge-types' protected paths and one-way doors: the merge only brought in content already on the base.
15. (agent call) A pull request's ticket is the one its head branch names (`<kind>/<prefix>-<ticket id>-<slug>`, as recorded pulls already parse it). A branch that names no ticket gets no blocker check. A blocker is open while its status is not closed, read the way `docket ready` reads it: the local ticket, or a foreign ticket through the configured repos. A foreign blocker docket cannot read refuses with `unavailable`. A ticket left open after merging for the owner's trial still blocks its dependants' merges.
16. (agent call) A dependency blocks both start (as today) and merge. Order two builds that run side by side by adding the dependency after both start. No separate merge-only edge kind.
17. (agent call) A clean tip merge carries merge-types' "review clean" evidence (its decision 10) the same way it carries Approve; the gate evidence comes from decision 11's rerun. Without this, personal projects would lose their review on every tip merge.
18. (agent call) **Work branch record** in `docket.toml` on the default branch, beside `work_branch`: `work_branch_epic` (the epic ID) and `work_branch_until` (a ticket ID, usually the epic, or a date). The epic closing always ends the branch; `work_branch_until` can end it earlier. The branch name contains the epic ID. Free-text end conditions are refused: `docket check` must be able to tell when one is met. `release_branches` lists the declared release branches. The owner's local work branch registration (`docket work-branch`) keeps working for projects whose `docket.toml` has not reached the default branch, with the same warnings.
19. (agent call) **"3 days behind main"**: the oldest commit on main's first-parent line that the work branch lacks is more than 72 hours old, read from cached origin refs with no fetch. Release branches never warn.
20. (agent call) The pull request into main also removes the `work_branch*` keys from `docket.toml` (as #416 does), so merging it ends the branch in one step. The `docket check` warning stays until that pull request merges.
21. (agent call) Records-only merges (`records_merge = true`) apply to pull requests into the default branch when it is the work branch. Today they apply only to a non-default work branch, so moving to main would quietly turn the opt-in off.
22. (agent call) Merge method is enforced by the merge hook: it refuses `--squash`, `--rebase`, `-s` and `-r`. Close-out already prints `--merge`. Turning off squash and rebase in each repo's GitHub settings is an owner step; agents do not change repo settings.
23. (agent call) Who does what. The coordinator watches for Conflicts on its open pull requests (the Pull requests screen, or close-out's trial merge) and runs one close-out tip-merge command, without waiting for a send-back. It merges the base tip with `--no-ff` and no edits, reruns the gate, and pushes. If git stops on a conflict or the gate fails, it aborts and sends a round to the build. The coordinator never merges the tip into a pull request that is only behind.
24. (agent call) Window: on the Pull requests screen a carried approval shows as Approved, with a line naming the carry; an open blocker shows as a line under the status and leaves Approve available; a pull request into a release branch shows as managed on GitHub with no Approve. The exact look comes from a design round with pictures before build.

### An epic work branch's lifecycle

One row per work branch. "Main" is the repo's default branch.

| State | Event | Next | Effect |
| --- | --- | --- | --- |
| none | owner merges a `docket.toml` naming branch, epic and until | active | builds and records target the branch |
| none | `docket.toml` names a branch with no epic or until | unrecorded | check warns "work branch has no epic and end condition" |
| unrecorded | epic and until recorded | active | warning clears |
| active | main gains a commit the branch lacks, older than 72 h | behind | check warns "3 days behind main" |
| behind | coordinator merges main into the branch (merge commit, no round) | active | warning clears |
| active or behind | epic closes, or until ticket closes, or until date passes | ended | check warns "ended: open the pull request into main today" |
| ended | coordinator opens the pull request into main, removing the `work_branch*` keys | closing | warning names the pull request |
| closing | the pull request merges (owner Approve, merge commit) | none | builds target main; open pull requests are retargeted |
| closing | main moves and the pull request conflicts | closing | coordinator tip merge (decision 23) |
| any | a second epic branch for the same repo | refused: one work branch per repo | |
| none | anything about a declared release branch | none | no warning, no agent merge |

Rules:

- None: every build branches from main and its pull request targets main.
- Active: the epic's builds target the branch; nothing of the epic reaches main except through the closing pull request.
- Behind: warns until main is merged in; never blocks a build.
- Ended: warns at every `docket check` until the closing pull request merges; the coordinator opens it the same day.
- Closing: the closing pull request is a normal pull request: merge commit, owner Approve, carry over a clean tip merge.
- A release branch is never a work branch, never warns and never gets an agent merge.

### A pull request after main moves

| GitHub says | Coordinator | Verdict at the new head | Owner |
| --- | --- | --- | --- |
| Mergeable, behind | nothing | unchanged | nothing new |
| Conflicts; git's merge is clean, gate passes, no visual overlap | tip merge, push | `approval_carried` | nothing new |
| Conflicts; same, visual overlap | tip merge, build retakes pictures | `stale` | Approve again |
| Conflicts; git stops, or gate fails | round to the build | `stale` after the fix | Approve again |

## Acceptance checks

- **Carry.** A pull request approved at A whose base moves: after the coordinator's tip merge, `docket pull show --json` returns `approved: true`, `reason: approval_carried`, `approved_head: A`; the merge hook allows the pinned merge at the new head. Baseline: today the same head reads `stale` ("head changed"); 18 pull requests were approved twice in the week, 51.7 h from first Approve to merge.
- **No carry.** Each of these returns `stale`: a merge with a hand-resolved conflict, a merge with one extra edit, an extra commit after the merge, a rebase onto main, a second parent that is not on main's first-parent line, and a visual ticket whose merge touched one of its own files.
- **Rounds.** Over one live week after the build: no build round whose only work is merging the tip or retaking pictures without visual overlap. Baseline: 12 in the week to 12-19.
- **Send-backs.** Every conflict send-back in that week names a merge git cannot complete cleanly, or a failed gate after one. Baseline: 26 conflict send-backs, all counted without that distinction.
- **Order.** A pull request whose ticket waits on an open ticket in another repo returns `approved: false`, `reason: blocked`, `blockers` naming it, even with Approve at its head; closing the blocker turns it into `owner_approved` with no other action. Baseline: 2 merge-order holds open now (nwi.13, nwi.14) and 4 more orders in notes; target: none filed.
- **Branch warnings.** On a fixture repo: a work branch whose epic is closed warns the same day; one 3 days behind main warns; one with no epic recorded warns; a declared release branch never warns. Replayed on docket's history, the old branch would have warned on 12-14, the day its epic closed. Baseline: five days unflagged, 1,544 commits of drift.
- **Method.** The merge hook refuses `gh pr merge --squash` and `--rebase`; every merge into main in the live week is a merge commit.
- **Migration.** After #416 merges: `docket branch --json` returns `work_branch: "main"`; #415 and #399 target main; an approval recorded at their head before the retarget still reads `owner_approved`.
- **Outside the code.** In the live week the owner approves each pull request once unless its content changed, and never files or reads a merge-order hold.

## Verification plan

- Core, carry: a pure function over a small commit graph (heads, parents, trees, the base's first-parent line) with one test per row of the "after main moves" table and each "No carry" case. Build the graphs in a temporary git repo in the test; the existing `docket-core` git-fixture tests are the seam.
- Core, verdict: extend `Store::merge_verdict` tests with the step table of decision 14, including composition with `records_only` and the merge-types reasons once those land.
- Core, blockers: reuse the foreign-blocker fixtures (`foreign_lock`, `foreign`) for a cross-repo open, closed and unreadable blocker.
- Core, check: `docket check` warnings on fixture repos with cached origin refs for each lifecycle row (unrecorded, behind, ended, closing, release branch).
- CLI: `docket pull show --json` tests per new reason, using the existing fake `gh` seam.
- Skills: close-out tip-merge command and `approved` tests (`test_closeout.py`) for clean, conflicting and gate-failing merges; dotfiles merge hook tests for the new reasons and the squash and rebase refusal.
- Window: rendered tests of the Pull requests rows after the design round.
- Last: the live week, measured with docket-p9m.7's method.

## Ask-first boundaries

- Widening "no other changes": resolving record-file conflicts, carrying across a rebase, or carrying when a merge driver produced the tree.
- Letting Approve override an open blocker, or a merge-only dependency kind.
- Any GitHub setting change (merge queue, protection, rulesets, squash and rebase off), or moving repos to an organization.
- Any agent merge into a declared release branch, or any change in a work project.
- Deleting the old work branch `feat/docket-dnc.37.3-split-desk` after #416.
- Changing linked projects' Rule 5 (base freshness), which this spec leaves as is.
- Any window change beyond decision 24, or a look not picked in the design round.

## Left to the builder

- Key names within decision 18, and how `docket branch --json` shows epic, end and release branches.
- The close-out tip-merge command's name and output.
- Warning wording within decision 4.
- How docket runs the three-way merge (for example `git merge-tree --write-tree`), as long as no locally configured merge driver changes the result.

## Migration

Docket moves back to main through #416, which merges `feat/docket-dnc.37.3-split-desk` into main and removes `work_branch` from `docket.toml`. After it merges, the coordinator moves the main and install checkouts to main, retargets the open pull requests (#415, #399) to main, tells running builds to merge main, and turns the merge-order holds on docket-nwi.13 and docket-nwi.14 into dependencies (docket-nwi.13 on skills sk-vk9, docket-nwi.14 on docket-nwi.13). Retargeting keeps the head, so approvals at that head still count. `docs/coordinator.md` and the house rules lose the integration branch: a blocker counts as done once merged into main. Skills and dotfiles already target their default branch; nothing moves there. Repos that do not yet run docket follow this spec when they migrate.
