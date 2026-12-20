## What changed

A self-started finishing round keeps its slot while the original pull request is open. `slot self` records the latest numbered report under the history lock. Capacity frees the slot when it sees a newer report or when the coordinator releases it. Edits to an older report do not count. The existing `Running + Freed` transition logs the release and reranks. New builds, design rounds, and terminal matching are unchanged.

## Evidence

- The supplied nwi.15 test failed on the unmodified implementation with the expected `1+1>1` assertion. Both capacity readers counted zero running jobs, and Pear received a grant while Apple was still working. The failing terminal was `t3br`.
- The final CLI regression test covers both overlapping capacity reads, an edit to the original `report.md`, and creation of `report-r2.md`. Both reads counted Apple and withheld Pear's grant until the new report. Reversing the report-round comparison made the new-report assertion fail (`Some(1)` instead of `Some(0)`); restoring it passed.
- Focused Clippy passed. The focused CLI slots, core slot history, and core slots suites passed 67 tests, with none ignored:

  ```sh
  timeout 600 nice -n 19 env CARGO_BUILD_JOBS=3 RUST_TEST_THREADS=3 /usr/sbin/mise exec -- cargo test --offline --locked -p docket-core -p docket-cli --no-default-features --test slots --test slot_history
  ```

- `docket check` in the main checkout returned valid with no errors and existing record warnings.

## Review notes

### Standards

Ready. Fixed Clippy findings by extracting the locked report read and ordered test fixtures, replacing a dropped `Result` with an explicit match, and using the repository's test file and assertion conventions. No lint exceptions. The merge from `fe67aacf` was clean; the six-file diff against that tip adds no changes to nwi.23's terminal matching. The state-machine skeleton principle kept both release paths on the existing `Freed` transition. No UI or other code outside the diff reviewed.

### Spec

Ready against docket-nwi.25 and build-slots decision 19. The original pull and old report no longer count as completion. The next numbered report frees the slot and Pear receives the grant. The core test also checks that an in-flight legacy self fix can be explicitly released while its pull remains open. Existing new-build, design-round, and terminal-fix tests passed. No claim about every possible reader ordering.

### Risk

Ready for the current binary. Real CLI tests replay the persisted baseline across processes and show both the hold and release. The history field is optional, and existing history-shape tests pass. In-flight finishing jobs from before this change have no report baseline, so they require explicit release. An unreadable report directory cannot free a running slot; a finishing self start refuses to take its grant if it cannot read the baseline. Mixed old/new binaries were not tested. Before the integration update, `git merge-tree` found no conflict with the local nwi.24 branch. The combined branch was not built; nwi.24 was not on the gated integration tip.

## Final gate

The gate passed at `849bec8629802b670ff3a1a262a06678e4230ff7` after merging integration tip `fe67aacfd97a59be2a02c00d1f3da70fb4861f0d`. The worktree is clean. [`gates.json`](gates.json) records the single gate command and exit 0. The first two gate attempts found Clippy violations (`gate-fail-1.log` and `gate-fail-2.log`); these were fixed before the pass at `74b257b1` and the subsequent integration rerun.

```sh
cd ~/dev/utils/docket && timeout 3600 python3 ~/.agents/skills/dispatch/scripts/closeout.py gate docket-nwi.25 --gate 'nice -n 19 env CARGO_BUILD_JOBS=3 RUST_TEST_THREADS=3 scripts/gate.sh'
```

```text
check_gate docket-nwi.25: ok
gates feat/docket-nwi.25-self-fix-slot: ok
```

Commits: `6d61b605`, `f0ec2da2`, `74b257b1`, and integration merge `849bec86`. No remaining build work, browser checks, or preview. No child agents or scratch windows. Build-owned command terminals, all exited: `t3br`, `t3bw`, `t3by`, `t3bz`, `t3c0`, `t3c1`, `t3c2`, `t3c7`, `t3c9`, `t3cd`, `t3ch`, `t3d7`.
