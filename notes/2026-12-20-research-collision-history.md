# Where pull requests collide

Ticket: docket-p9m.19. Decision draft: [Collision checks before a build slot](../docs/specs/collision.md).

The repeated collisions were narrower than the busiest directories. In skills, 17 of 21 conflict records pointed to Dispatch, with `closeout.md` the most frequent file. In docket, window code appeared in 17 of 29 records, but the late burst shifted to pull verdict code. Dotfiles recorded no conflict send-backs. Its hooks were busy, but the records do not justify treating the entire hook directory as one file.

## What the records show

The sample runs from December 12 00:00 to December 20 03:30 UTC, 2026. The earlier cut is December 19 19:32 UTC, the read time in docket-p9m.7. Counts are per `(pull URL, head)`, not per ticket or file.

| Repo | Conflict records by earlier cut | Conflict records in full sample | Distinct affected PRs | Replay: conflict / clean | Landed PRs, full sample |
| --- | ---: | ---: | ---: | ---: | ---: |
| docket | 26 | 29 | 26 | 28 / 1 | 423 |
| skills | 9 | 21 | 20 | 21 / 0 | 262 |
| dotfiles | 0 | 0 | 0 | none | 141 |

In the full sample, there were 18 docket records without `conflicts_with` and one dotfiles record without it ([dotfiles #80](https://github.com/rpmessner/dotfiles/pull/80), failed checks). These are not merge conflicts. The broader p9m.7 tip-merge measure was 275 of 403 merges in docket (68%), 105 of 231 in skills (45%), and 44 of 133 in dotfiles (33%). A tip merge can be routine, so this measure is not a conflict rate.

### Docket: window first, then pull verdicts

A record can count in more than one area. The replay returned a path under `crates/docket-window/` in 17 records, `crates/docket-cli/` in 7, and `crates/docket-core/` in 6. Two involved a `tickets/` or `builds/` path. Pull UI paths appeared in 6 records.

| Path | Replayed conflict records | Records with exact path overlap | Landed PRs touching path |
| --- | ---: | ---: | ---: |
| `crates/docket-window/src/pulls/view.rs` | 3 | 4 | 46 |
| `crates/docket-window/src/machines/view/pull_cards.rs` | 3 | 3 | 7 |
| `crates/docket-window/src/machines/view.rs` | 2 | 6 | 31 |
| `crates/docket-cli/src/pull.rs` | 2 | 3 | 17 |
| `crates/docket-core/src/pull/receipt/store.rs` | 2 | 2 | 15 |
| `crates/docket-window/src/input_tests.rs` | 0 | 5 | 105 |
| `docs/specs/docket.md` | 1 | 11 | 105 |

- [#302](https://github.com/rpmessner/docket/pull/302) and [#305](https://github.com/rpmessner/docket/pull/305) both conflict on `machines/view/pull_cards.rs` against `7610e467`. The latest merged PR touching that file before those sends is [#299](https://github.com/rpmessner/docket/pull/299). When #302 lands, the second recorded head of #305 still conflicts at `75909319`.
- [#423](https://github.com/rpmessner/docket/pull/423) and [#429](https://github.com/rpmessner/docket/pull/429) both conflict on the CLI pull command and the receipt store against `fe67aacf`. Both paths had just changed in [#425](https://github.com/rpmessner/docket/pull/425). Those two records account for both observed conflicts on each verdict path.
- Records are not safe to exclude. The replay for [#399](https://github.com/rpmessner/docket/pull/399) returns only `tickets/docket-nwi.14.md`. The replay for [#384](https://github.com/rpmessner/docket/pull/384) returns only `builds/docket-2hu/report.md`.

### Skills: Dispatch, with a second cluster in factory checks

17 records include `skills/dispatch/`. Six include `factory/`, the factory-check scripts, or the factory stage model. These groups overlap. Of the 12 records after the earlier cut, four conflict on `closeout.md` and three on `launch.py`; [#256](https://github.com/rpmessner/skills/pull/256) is the one replay that returns `factory/workers/builder/worker.md`.

| Path | Replayed conflict records | Records with exact path overlap | Landed PRs touching path |
| --- | ---: | ---: | ---: |
| `skills/dispatch/closeout.md` | 7 | 9 | 44 |
| `skills/dispatch/scripts/launch.py` | 4 | 8 | 66 |
| `skills/dispatch/scripts/closeout.py` | 3 | 10 | 67 |
| `skills/dispatch/scripts/go-state.py` | 3 | 4 | 31 |
| `skills/dispatch/scripts/test_go_state.py` | 3 | 5 | 31 |
| `skills/dispatch/scripts/test_closeout.py` | 2 | 11 | 73 |
| `factory/workers/builder/worker.md` | 1 | 1 | 6 |
| `.claude/skills/verify-factory-stage-log/FactoryStageLog.tla` | 2 | 4 | 9 |
| `scripts/check_factory.py` | 2 | 2 | 7 |

[#243](https://github.com/rpmessner/skills/pull/243) is the last base PR to touch `closeout.md` before all four late conflicts on that file ([#253](https://github.com/rpmessner/skills/pull/253), [#255](https://github.com/rpmessner/skills/pull/255), [#257](https://github.com/rpmessner/skills/pull/257), [#263](https://github.com/rpmessner/skills/pull/263)). It also last changed `launch.py` before the three late conflicts on that file ([#250](https://github.com/rpmessner/skills/pull/250), [#256](https://github.com/rpmessner/skills/pull/256), [#261](https://github.com/rpmessner/skills/pull/261)). This identifies a shared base edit, not the exact edit that GitHub reported as conflicting.

### The incident named in the ticket was not one queue

The PR links in the local `builds/<ticket>/loop.md` files, matched to the sent-back heads and cached branches, tie the named cases to these paths:

| Ticket and PR | Paths returned by the replay, shortened to file names |
| --- | --- |
| skills `sk-czw` #247 | verify-merge-approval `SKILL.md` |
| skills `sk-xr6.14` #246 | `check_factory.py`, `test_check_factory.py` |
| skills `sk-0kq.8` #250 | `launch.py` |
| skills `sk-cez` #256 | `launch.py`, builder `worker.md` |
| skills `sk-1fi` #263 | `closeout.md` |
| skills `sk-e7g` #261 | `launch.py`, `FactoryStageLog.tla`, `FactoryTables.tla`, `mutants.py` |
| skills `sk-tyn` #266 | `go-state.py`, `test_go_state.py` |
| docket `docket-bzn` #423 | CLI `catalog.rs`, CLI `pull.rs`, receipt `store.rs` |
| docket `docket-p9m.15` #429 | CLI `pull.rs`, receipt `store.rs`, verify-merge `SKILL.md` |
| docket `docket-m5x` #431 | platform `lib.rs` |

Three of seven skills cases conflict on `launch.py`, and two of three docket cases conflict in the pull verdict. The others do not share those conflict paths. This table does not say the other cases edited no paths in common. It identifies where the replay actually stops.

### Dotfiles: high traffic without a conflict record

62 of 141 landed PRs touched `agents/claude-hooks/`. `AGENTS.md` appeared in 51, `agents/claude-hooks/docket-owner.py` in 23, and `agents/claude-hooks/merge-approval.py` in 12. With no recorded conflict, these are counts of changed files, not evidence that these files conflicted or that dotfiles had no conflicts out of band.

## What to change first

- Compare exact paths when granting a slot, in the same repository and target branch. Use area names to help coordinators ask about scope. The conflict records do not support blocking an entire crate, `skills/dispatch/`, or all hooks. For instance, docket's main window test file changed in 105 landed PRs and showed exact overlap five times in this selected sample, but did not appear in a replayed conflict.
- Keep overlap in view until the first change lands, not just until its build stops. Several PRs still needed fixes after another same-file PR landed. The merge-strategy spec already determines when a PR can merge. Do not create a second ordering rule.
- If the same paths keep delaying work after the pilot, look first at splitting the independent procedures in skills' `closeout.md`, then measure again. `launch.py` and docket's pull verdict command and receipt store are candidates only where an independent change can avoid editing the shared path. Do not split the factory worker or dotfiles hooks on this evidence alone.

## Sources and replay method

`docket pull sent-back --json` is machine-local. Run it once, filter by GitHub repo and the UTC window, and use non-null `conflicts_with` to count conflicts. The record gives the head and target branch name, but no target SHA, path list, or opening time. GitHub CLI was unauthenticated. This analysis uses the brief's fallback, local Git, not current GitHub PR status or file lists.

| Repo | Pinned cached branch tip |
| --- | --- |
| docket `origin/main` | `8b9a5d5c3911a16eae6e54a261a36faaef3e6e7c` |
| docket `origin/feat/docket-dnc.37.3-split-desk` | `9d4c274f6ca2c06c0f2a86c626ce7ad56c5a7cfc` |
| skills `origin/main` | `82c2f470fbc7cfda7088d7bba3d2c1c4e6a0656b` |
| dotfiles `origin/master` | `02e42c2c68efe74fd2c37c08605f5713ea379af1` |

1. Walk `git log --first-parent --format='%H%x09%ct%x09%P%x09%s' TIP`. Count distinct two-parent `Merge pull request #N from ...` commits in the window, by repository and PR number. Exclude docket's work-branch promotions #67, #162 and #177. For landed paths use `git diff --name-only --no-renames -z MERGE^1 MERGE`. That describes the change that landed, including conflict edits. It does not measure the author's original scope. Squash, rebase, or merges off these first-parent lines are absent.
2. For each recorded conflict, walk the named target's pinned first-parent line and choose the first commit with committer time no later than the send time. Compute `git merge-base TARGET HEAD`, then intersect the `git diff --name-only --no-renames -z` paths from that base to each side. Separately run Git 2.56.1 `git merge-tree --write-tree --name-only --no-messages -z TARGET HEAD`. Use a temporary object directory with the repo objects as alternates. Status 1 gives the replay conflict paths after the result tree ID. Count each path once per record. The first-parent base-history lookup for an example path gives the latest base PR that touched it, not a causal attribution.
3. All 50 recorded heads were present. One case, docket [#160](https://github.com/rpmessner/docket/pull/160) at `a0077a92`, replays clean against inferred base `d70a2156`; it stays a recorded conflict with no attributed file. Do not replace the observed count with the replay count. Commit times are a proxy for the base GitHub saw. A record may also describe a different transient head or conflict state than this reconstruction can verify.

All 49 reproduced conflicts had an exact shared path. This is a retrospective check against the advanced target, not an estimate of prediction accuracy at grant time. These sources do not show which jobs were simultaneously eligible to start, their original Touches lists, or which clean sibling PRs would have been delayed. They also miss conflicts resolved without a send-back. Use a record-only week to measure those costs before enforcing waits.
