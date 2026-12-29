# docket-boo.2: Merge round after #641

Merge commit `7cc21b46343943cbe46f3062010b35319426f60a` keeps the PR and slot states from #644 and the blocked groups from #641. `git fetch origin` exited 128 with `git@github.com: Permission denied (publickey).` The cached `origin/main` already pointed to #641's merge, `43534e08d5c188a916a023470742feadb6721a35`, and the commit records that exact second parent. The worktree is clean. Nothing was pushed.

## What changed

- The blocked lane uses `Cause::Pull` from the existing ticket-state answer. It groups an open request for Approve under `{"kind":"pull","category":"waiting_for_you","project":"/example/alpha","url":"https://github.com/example/alpha/pull/2"}`. It does not read the forge again to build the group.
- An approved, unmerged PR no longer keeps its own ticket under Waiting for you. A different ticket that depends on that work counts under the ticket it needs, whose state can be Finishing up or Stuck.
- The merge preserves the JSON scope rules from #641. The resolver can follow causes outside the selected project, but those projects' tickets do not add to the selected count. `docket stalled --json` still matches the saved fixture byte for byte.

## Evidence

The new compiled CLI test, `approved_unmerged_work_and_a_pull_waiting_for_review_group_by_their_actual_causes`, first failed because the first group was `ticket / other_work` instead of `pull / waiting_for_you`. It now checks the owner group for `alpha-5`, including the source project and PR URL. It also checks that `alpha-4` counts under `alpha-1`, the Finishing up ticket with an approved but unmerged PR. The forge double recorded exactly one listing.

The focused run passed clippy with warnings denied, 17 core ticket-state tests, 62 CLI unit tests, 6 ticket-state CLI tests, and all 33 stalled tests. `scoped_queues_share_one_observation_and_keep_repo_slot_order` checked `crates/docket-cli/tests/fixtures/unscoped-stalled.json` as bytes. The December replay, GitHub outage double, and scratch grant-order checks from [the first report](report.md) ran again. `docket check` in the main checkout returned valid with no errors.

## Review notes

- **Standards.** The join adds one target to the existing resolver. It doesn't add state rules. Preflight caught the merged report function two lines over the lint limit; the pull-hold lookup now has its own method. No open findings.
- **Spec.** The two PR cases group separately, and the foreign-chain and circle tests still pass. Nothing changed in the window. No open findings.
- **Risk.** The group uses the same pinned PR answer as the ticket row and makes no new forge call. The unchanged tool JSON and no-write scratch checks passed. No open findings.

No remaining work in this merge round. No browser preview or walkthrough was needed for the CLI change.

## Final gates

All six unchanged commands exited 0 on `7cc21b46343943cbe46f3062010b35319426f60a`. The receipt is `~/dev/utils/docket/builds/docket-boo.2/gates.json`. The workspace gate took 1,116 seconds, including 486 waiting for a slot. Final output: `gates feat/docket-boo.2-pr-state: ok`.

```sh
cd ~/dev/utils/docket
timeout 7500 python3 ~/.agents/skills/dispatch/scripts/closeout.py gate docket-boo.2 --gate-timeout 7200 \
  --gate 'nice -n 19 env CARGO_BUILD_JOBS=3 RUST_TEST_THREADS=3 scripts/gate.sh' \
  --gate 'timeout 900 env CARGO_BUILD_JOBS=3 RUST_TEST_THREADS=3 bash .agents/skills/verify-slots/verify-slots.sh' \
  --gate 'timeout 900 env CARGO_BUILD_JOBS=3 RUST_TEST_THREADS=3 bash .agents/skills/verify-collisions/verify-collisions.sh' \
  --gate 'timeout 600 env CARGO_BUILD_JOBS=3 RUST_TEST_THREADS=3 bash .agents/skills/verify-carry/verify-carry.sh' \
  --gate 'python3 -B -m unittest discover -s .agents/skills/verify-merge' \
  --gate 'nice -n 19 env CARGO_BUILD_JOBS=3 RUST_TEST_THREADS=3 python3 .agents/skills/verify-merge/verify-merge.py "$HOME/dev/dotfiles/agents/claude-hooks" "$HOME/dev/utils/skills/pi/house-guard/index.ts"'
```

Herdr command terminals, all exited: `t9z0`, `t9z2`, `t9z4`, `t9z5`. No child agents or scratch windows ran.
