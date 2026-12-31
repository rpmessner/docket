# Merge friction in the first week back on main

Docket recorded **32 conflict send-backs across 156 landings**, up from 26 across 403. Merge and picture-only rounds persisted, including rounds with no changed path in common. Every default-branch landing used a merge commit. The records establish repeat approvals and at least one manual PR-order hold, but do not give a complete count of either.

## Which week this measures

The window is **2026-12-21 16:10:29 UTC to 2026-12-28 16:10:29 UTC**, end exclusive. It starts at the Git committer time of [Docket #416](https://github.com/rpmessner/docket/pull/416), which returned Docket to `main`. GitHub records that merge one second later. This is the first main-era week, not proof of seven days of uniform deployment or use:

- [Docket #420](https://github.com/rpmessner/docket/pull/420) and [#422](https://github.com/rpmessner/docket/pull/422) landed carry and dependency-based merge order on the old work branch on December 19. The [score-week setup](../docket-p9m.19.4/report.md) records Docket revision `40833877` installed and running before the December 20 21:27 UTC start. Both features are ancestors of that revision and of #416. The [#497 close-out log](../docket-e7x.3/loop.md) also records a main-era install by December 21 19:16:55 UTC.
- [Skills #247](https://github.com/rpmessner/skills/pull/247) landed `closeout.py tip-merge` at Git time December 20 19:15:38 UTC. [Dotfiles #140](https://github.com/rpmessner/dotfiles/pull/140) landed support for `approval_carried` on December 19. Live failure output proves `tip-merge` ran by December 22 20:21:56 UTC for [Dotfiles #154](https://github.com/rpmessner/dotfiles/pull/154), and by December 23 15:11:40 UTC for [Docket #551](https://github.com/rpmessner/docket/pull/551). There is no exact first-use time or complete record of which coordinators used it. The Skills holds by early December 28 also record a pause for the replacement workflow.

The comparison uses the [December 12–19 baseline](../docket-p9m.7/report.md). That Docket week was mostly on the old work branch. The return to main, lower merge volume, and changing coordinator workflow make this a comparison of observed weeks, not an estimate of what the strategy alone caused.

## The comparison

| Docket measure | Baseline | Main-era week |
|---|---:|---:|
| Conflict send-back records | 26 on 23 PRs | 32 on 26 PRs |
| Conflict records per 100 landings | 6.45 | 20.51 |
| Rounds only for merging the tip, fixing its conflicts, or retaking pictures | 12 | At least 37 in dated briefs |
| PRs approved at more than one head; time from first Approve to merge or cutoff | 18; 51.7 h | 10 in coordinator logs; full count and total hours unavailable |
| Open manual merge-order holds | 2 at baseline read | Week-end snapshot unavailable; 0 open at December 31 read |
| Default-branch PRs landed by merge commit | Not audited in baseline | 156 of 156 |

| Other repo | Baseline conflict records per 100 landings | Week conflict records per 100 landings | Week default-branch PRs landed by merge commit |
|---|---:|---:|---:|
| Skills | 9 / 231 = 3.90 | 28 on 26 PRs / 139 = 20.14 | 139 of 139 |
| Dotfiles | 0 / 133 = 0 | 0 / 26 = 0 | 26 of 26 |

The send-back counts are local records with a non-null `conflicts_with`, one per PR and head. They include one Skills record without a recorded delivery. They exclude three Docket and one Dotfiles record without a conflict marker. There were 123 of 156 Docket landings with a default-branch tip merge on the PR's first-parent side, 119 of 139 in Skills, and 7 of 26 in Dotfiles. This topology check is narrower than the baseline's count of merges anywhere on the PR side. It cannot tell why a tip merge happened or whether a worker was recalled.

## Acceptance checks

### Rounds: the zero target was missed

The baseline included rounds to resolve real conflicts. The 37-round lower bound uses the same broad definition. It counts Docket `brief-rN.md` files whose scope says the only work is merging, recapturing for a moved base or head, or rerunning the checks that go with that work. Each has a dated `loop.md` reference in the window. The count omits bare conflict notices, undated files, and mixed rounds that also request a product change. Those exclusions make 37 a lower bound, not a census.

Two exact no-overlap examples are [round 3 for the PR type row](../docket-sux/brief-r3.md), merge `f4161942`, and [round 4 for Send back](../docket-p9m.23/brief-r4.md), merge `41a3e005`. Both briefs required new captures because the base moved. For each merge, the paths changed from its first parent to the merge have an empty intersection with the PR's paths from the merge base to the first parent. The [graph-round brief](../docket-yxv/brief-r4.md) gives another example: publish required recapturing the same head after `main` moved from `72d3ad76` to `951833cb`. The Git diff between those bases contains only build documents, a research note, and a ticket. These are publish rounds, not evidence of a bad carry verdict on an already-approved PR.

### Send-backs: real conflicts are common, but the rule did not always hold

The send-back file names the branch, not its exact tip. For 12 Docket records and one Skills record, a dated brief names the same PR and head, the exact base SHA tried, and Git's `CONFLICT` output. A replay of each exact pair with `git merge-tree --write-tree` returned a conflict. The docket PRs were #546, #549, #551, #554, #556, #560, #561, #562, #627, #632, #633, and #642. The Skills PR was #359. Each replay used a temporary bare repo with read-only access to the source objects and without local or global merge drivers.

All 60 recorded conflict heads also conflicted with the default-branch commit inferred from the send-back time and first-parent Git history. The latest stored PR observation *before* each send-back had an older base and replayed cleanly. That earlier observation cannot stand in for the exact base at send-back. The 47 inferred-only cases corroborate the conflict labels but do not prove what the coordinator tried.

There is a counterexample outside the conflict-marker store. [Dotfiles #154, round 3](https://github.com/rpmessner/dotfiles/blob/7c9562aae965dbb04325b603b68efc7c8d4dbb54/builds/dot-1d0/brief-r3.md) was sent to a build by `tip-merge` after a commit-message hook rejected the default merge message. The exact recorded pair merges cleanly in the replay. The failure came from the trial's `git merge` invocation, before the close-out gate on a merge commit. It is not in the 60 conflict records and does not satisfy the spec's conflict-or-failed-gate rule.

### Outside the code: repeat Approve and manual ordering still occurred

Docket coordinator logs contain `owner approved this head` for at least two distinct heads on #515, #519, #546, #549, #551, #554, #556, #561, #576, and #580. There are three heads on #554. This is a lower bound from logs, not the baseline's full receipt join. A round can be missing from the logs, and two approvals do not by themselves show an unnecessary re-approval.

[Docket #556](https://github.com/rpmessner/docket/pull/556) is a receipt-checked example. Owner/window records give December 23 14:59:46 UTC at `11b8556a` and December 24 20:45:22 UTC at `ac4d15fe`. GitHub records the merge at December 24 20:45:53 UTC, **29.77 h** after the first Approve. The [build log](../docket-ys4/loop.md), the pinned conflict in [round 5](../docket-ys4/brief-r5.md), and the intervening Git history show why this was not a pure carry case: the head includes a conflict resolution and later standalone document commits. The full receipt scan and the equivalent of the baseline's 51.7 h total are unavailable. The observed repeats do not establish how often clean tip merges kept or lost approval.

The surviving hold files had no manual merge-order holds at the December 31 read (6 Docket records, 5 Skills, and none in Dotfiles). They cannot answer what was open at the end of the week or what the owner read. One dated use of a manual PR-order hold survives in the [Skills research-retirement loop](https://github.com/rpmessner/skills/blob/cb1d42288c040f6890ea1d8166775a7248c0374e/builds/sk-xr6.21/loop.md): at December 21 21:38:17 UTC the coordinator recorded `docket hold --waits-on` [Skills #263](https://github.com/rpmessner/skills/pull/263) to avoid resolving the same conflicts twice on its dependent branch. The log records release at December 22 01:04:32 UTC after #263 merged. A zero in the current snapshot is not a zero for the week.

### Method: every default-branch landing was a two-parent PR merge

All 321 GitHub PR merge SHAs matched the corresponding default branch's first-parent commits one for one. Every commit in the window on those three first-parent lines had exactly two parents, and the second parent was the PR's GitHub head. There were no extra direct commits, squash merges, or rebases on those lines. This audits actual outcomes; it does not exercise a live hook refusal.

## Sources and recheck

Read on December 31, 2026. The cached Git refs were Docket `origin/main` at `b1780c565`, Skills `origin/main` at `cb1d4228`, and Dotfiles `origin/master` at `7c9562aa`. The GitHub query for each repo was:

```sh
gh pr list -R "rpmessner/$repo" --base "$branch" --state merged --limit 500 \
  --search 'merged:2026-12-21..2026-12-28' \
  --json number,mergeCommit,mergedAt,headRefOid
```

Filter `mergedAt` to the exact UTC window above. Compare those merge SHAs and heads with `git log --first-parent --format='%H %P %cI %s' <pinned-tip>` filtered to the same window. For a landed PR's tip-merge count, check `git rev-list --first-parent --min-parents=2 --parents <merge>^1..<merge>^2` for a two-parent commit whose second parent is on the default branch's first-parent line. For the round-overlap examples, intersect `git diff --name-only $(git merge-base <merge>^1 <merge>^2) <merge>^1` with `git diff --name-only <merge>^1 <merge>`; both example intersections are empty.

The remaining reads follow the baseline's evidence: local Docket data under `sent-back/rpmessner` and `pull-observations/rpmessner`, repo-local owner receipts and hold files under the Git common directory's `docket/` subdirectory, and the three main checkouts' `builds/` records. Count send-backs by their recorded `at` time, and date each round by the loop entry that names its brief. Owner receipt data was checked on the named example only. There was no durable historical hold snapshot.

The week establishes the merge method and shows that avoidable rounds persisted. To score the replacement workflow against the remaining targets, record the deployed versions and keep the exact base and head with each send-back, the round reason and overlap decision, owner receipt history, and hold starts and releases. Without those records, another clean merge count would still leave the approval and ordering questions open.
