# docket-p9m.11 build report

## Changed

- `docket check` and `docket branch --json` warn when the epic closes, its end date arrives, the oldest missing first-parent commit on the default branch is more than 72 hours old, or the work branch has no epic/end record. Branch resolution reads cached refs and does not fetch. Check rejects free-text end conditions and a work branch listed in `release_branches`.
- The merge verdict returns `release_branch`, `approved: false`, `approved_at: null` for eligible release targets. Existing target, recording and linked freshness refusals come first. Neither an exact owner receipt nor the records exemption can authorize a release merge.
- Opted-in, unlinked repos can use `records_only` when the default branch is the work branch. Required checks and the complete file-list rule still apply. The README and coordinator guide describe the branch settings and what to do when an epic branch ends. No window behavior changed.

## Evidence

- Test-first failures: the records model reported `Stale` instead of `RecordsOnly` for an opted-in main target; the CLI returned `missing` instead of `release_branch` for staging; branch warnings were absent and `check` accepted free text. The corresponding tests now pass.
- `cargo test -p docket-cli --no-default-features --locked --test branch_warnings --test receipt`: 7 branch tests and 27 receipt tests passed. The split-desk fixture warns on 2026-12-14 when `docket-dnc.37.3` closes on cached work, even before cached main moves. It keeps warning after a local config edit and clears once cached main drops the `work_branch*` keys. Separate fixtures cover the exact 72-hour cutoff and off-first-parent commits.
- The merge verification reported zero discrepancies across 76 receipt cases, 441 file sets and 137 command checks. Python, shell and Pi were switched and agreed. The records model covered 9,072 cases: 160 `records_only`, including 64 for the default work branch, and 594 `owner_approved`. The CLI command contract suite passed 53 checks.

## Review

- **Standards:** Fixed lint findings in the branch reader, tests and the window fixture; moved branch JSON output into the existing CLI branch module. Workspace Clippy is clean. Warnings are derived snapshots, not a new persisted workflow. No protected files changed.
- **Spec:** All ticket acceptance checks are covered. As confirmed with the coordinator, ended warnings stay offline and do not name a closing PR. This does not change target rules for closing PRs: a PR into main can still answer `wrong_target` while a different work branch is configured. No live migration or window behavior reviewed.
- **Risk / Merge Danger:** The command guards continue to refuse any verdict with `approved: false`, including `release_branch`. The release guard fixtures include exact approval, linked preflight ordering and an attempted records-only bypass. `pull show` remains version 1 and release refusals keep the six-key shape. Apply release declarations on the committed config and fetch before relying on them. Unlinked records merges into main now work only with the existing explicit opt-in and checks.

## Try it

No preview or walkthrough applies. From the feature worktree, run `cargo test -p docket-cli --no-default-features --locked --test branch_warnings --test receipt`. Look for the split-desk replay and release refusal tests. To inspect a configured checkout yourself, run `docket branch --json` with the new binary and read its `warnings` array; `docket check` prints the same branch warnings.

## Commits and gate receipt

- `fefea1df` Track epic work branches and refuse release targets.
- `6ffd5ed3` Use an explicit branch policy in the window fixture.
- Passing HEAD: `6ffd5ed3bfaa9efc5763fd0cf7c8a68c64e1366f`. The cached integration tip was `793ad20291e89ba9098e58b966c2a83f140f1ef5`, already an ancestor. The worktree is clean. Nothing was pushed.

Ran `timeout 3600 python3 ~/.agents/skills/dispatch/scripts/closeout.py gate docket-p9m.11` from the main checkout with these `--gate` values, in order:

```sh
nice -n 19 env CARGO_BUILD_JOBS=3 RUST_TEST_THREADS=3 scripts/gate.sh
python3 -B -m unittest discover -s .agents/skills/verify-merge
timeout 600 nice -n 19 env CARGO_BUILD_JOBS=3 RUST_TEST_THREADS=3 python3 .agents/skills/verify-merge/verify-merge.py "$HOME/dev/dotfiles/agents/claude-hooks" "$HOME/dev/utils/skills/pi/house-guard/index.ts"
timeout 60 nice -n 19 python3 -B crates/docket-cli/tests/commands.py "$PWD/target/debug/docket"
```

Final output: `check_gate docket-p9m.11: ok` and `gates feat/docket-p9m.11-epic-branch: ok`. `builds/docket-p9m.11/gates.json` records exit 0 for all four commands. The previous gate's window fixture Clippy failure is in `gate-fail-1.log`; the second commit fixes it.

No test agents or scratch windows were started. Labelled command terminals have exited: `t33g`, `t33k`, `t33n`, `t33s`, `t33x`, `t33y`, `t340`, `t347`, `t348`, `t34c`, `t34d`, `t34f`, `t34h`, `t34j`, `t34k`, `t34m`, `t34n`, `t34p`, `t34r`.
