# docket-p9m.20 round 2: Integration merge

## What changed

- `623375b5f4f1dddb5a98495f80c933c1cd3bde62` merged cached integration tip `28856c2b`. The only conflict was in `crates/docket-core/src/pull/receipt/store.rs`: both branches inserted a method before `open_blockers`. I kept both bodies unchanged. `merge_evaluation` explains the exact-head verdict. Integration's `row_explanation` still reads release-target and blocker details without reading receipts or deciding whether to merge. Both public types stayed exported in `crates/docket-core/src/pull/receipt.rs`.
- `ec09d72728cb42b71c8f4de6b43b6d5b6cff8622` merged the newer cached integration tip `5ee53984` after the coordinator's update. Git reported no conflicts. This merge did not change any p9m.20 source or test file.

Both commits have two parents. No fetch, rebase, or push. The worktree is clean.

## Evidence and review

- **Standards.** No open findings. The resolution keeps the two read-only methods separate because they answer different questions. The diff against the brief's base `40833877` passed `git diff --check`.
- **Spec.** No open findings. The [first-round report](report.md) records the original RED run. After the conflict resolution, all 11 exact-head explanation tests passed, including the literal expected verdict and agreement with `merge_verdict`. The second merge did not alter those tests. Compared with integration tip `5ee53984`, there is no delta in the window, CLI, existing core integration tests, or existing `merge_types` tests. This ticket adds no screen or CLI output, so there were no after captures to retake. Inline requirements rendering remains docket-sux work.
- **Risk.** No open findings. `Store::merge_evaluation` still uses the same verdict path as `merge_verdict`; the window row API still does not call it. The agreement tests and the full workspace gate passed. The gate includes the unchanged CLI receipt tests for v1 and head-bound check entries. No live GitHub or manual window check was needed for the resolution.
- `docket check` in the main checkout returned zero errors and unrelated warnings about the work branch and uncommitted tickets.

## Gate at the final head

The isolated gate passed at both merge commits. The final `gates.json` records exit `0` for `ec09d72728cb42b71c8f4de6b43b6d5b6cff8622` against cached integration `5ee53984cd9ed73f99097125717a324c31678642`. The only recorded command is the value of `--gate` below. Rust and shell tests used a private `XDG_RUNTIME_DIR` and `HC_SOCKET` with no real `hc` on `PATH` while docket-nwi.31 is open.

```sh
cd ~/dev/utils/docket
timeout 6000 python3 ~/dev/utils/skills/skills/dispatch/scripts/closeout.py gate docket-p9m.20 --gate-timeout 5400 --gate 'nice -n 19 env CARGO_BUILD_JOBS=3 RUST_TEST_THREADS=3 PATH=/usr/local/sbin:/usr/local/bin:/usr/sbin:/usr/bin:/sbin:/bin:~/.cargo/bin XDG_RUNTIME_DIR=/tmp/docket-p9m.20-gate.khj2gHDf HC_SOCKET=/tmp/docket-p9m.20-gate.khj2gHDf/hc.sock scripts/gate.sh'
```

```text
check_gate docket-p9m.20: ok
gates feat/docket-p9m.20-verdict-explain: ok
```

No build work remains. Publication is with the coordinator. No agents, preview, or scratch window started. Finished command terminals for retirement: `t54x`, `t54y`, `t55s`.
