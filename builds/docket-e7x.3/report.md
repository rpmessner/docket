# docket-e7x.3: bring the old work branch into main

## What changed

Branch `chore/docket-e7x.3-work-into-main` fast-forwarded to the coordinator's merge `9d4e3cab0d9f209c40db39d392e68b9605448bc4`, then merged main at `070066c4811578e3c0ba09d53870a0c66d87233e` without conflicts. Final merge commit: `c68e8cd1aa8de9752558f60b4a6f63095f164081`. No standalone edits or commits. Nothing was pushed or installed.

`docket.toml` matches main byte for byte. It sets `prefix = "docket"`, `advisory_checks = ["mac"]`, and `[docs]` with `allow = [".agents/skills/**/*.md"]` and `legacy = []`. It has none of `work_branch`, `work_branch_epic`, or `work_branch_until`.

## Evidence

`git merge-base --is-ancestor <pin> HEAD` exited 0 for `87e8c8a9`, `4b438090`, `9b282791`, and `070066c4`. `git status --porcelain=v1` was empty after the gate.

| Diff command | Result |
| --- | --- |
| `git diff origin/feat/docket-dnc.37.3-split-desk HEAD --stat` | 44 files changed, 2516 insertions, 332 deletions |
| `git diff origin/main HEAD --stat` | 102 files changed, 6242 insertions, 636 deletions |

Neither diff deleted a file. `git show --remerge-diff` found no manual changes in `c68e8cd1`. The only manual resolutions in `9d4e3cab` were the main versions of `tickets/docket-1ph.8.md`, `tickets/docket-krs.md`, and `tickets/docket-xg4.38.md`. Those versions replace open status and stage metadata with closed records, without dropping body text or notes. The old `work_branch` line was removed as intended. No unintended loss from either tip was found.

## Review notes

### Standards

Ready. Both base diffs passed `git diff --check`. Review covered the integration and resolution hunks, not a fresh review of all inherited features. No new findings.

### Spec

Ready. The old tip contains #469, #492, #493, and #494; that tip and the current main tip are both ancestors. `docket.toml` matches main and parses without overrides. No new updater or machine-tab work entered this slice.

### Risk

Ready for coordinator review. The shared-config check parsed the exact committed TOML and asserted all three override keys were absent. The patch against main has the same `git patch-id --stable` before and after the #496 merge, `97bd0f4bf38c44999668da6d7eb4c858bec0c90a`. `scripts/updater_schedule.py` is unchanged against main. No new integration findings. Mac receipt acceptance and live UI were not checked. The build did not contact `work_mac`.

## Final gate

Ran from the main checkout in Herdr terminal `t5pb`:

```sh
cd ~/dev/utils/docket && timeout 3600 python3 ~/.agents/skills/dispatch/scripts/closeout.py gate docket-e7x.3 --gate 'nice -n 19 env CARGO_BUILD_JOBS=3 RUST_TEST_THREADS=3 scripts/gate.sh'
```

Exit 0. `builds/docket-e7x.3/gates.json` records the exact command and passing head `c68e8cd1aa8de9752558f60b4a6f63095f164081` against base `070066c4811578e3c0ba09d53870a0c66d87233e`.

```text
check_gate docket-e7x.3: ok
gates chore/docket-e7x.3-work-into-main: ok
```

The first gate, `t5n3`, failed at the known pull-observation lock flake: `records_pin_changes_without_capacity_and_keeps_a_return_to_an_earlier_pin` returned `WouldBlock`. See `gate-fail-1.log`. I stopped the retry `t5nv` while it waited for a slot when main moved, as directed. See `gate-fail-2.log`. All three gate terminals exited. No test sessions were started.

## Remaining work

Publication and landing belong to the coordinator. The updater's history check, the rejected reason in the machine tab, and verifying the Mac receipt after landing remain outside this slice.
