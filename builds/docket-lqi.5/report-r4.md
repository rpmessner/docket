# docket-lqi.5 — split Mac launch diagnostics

Commit `3474b73ef7c99ee7c552319135e7b73f91969a91` on `fix/docket-lqi.5-focus-split`. Only `scripts/mac/launch.py` and `scripts/mac/test_launch.py` changed. Clean worktree. No push, child terminals or Mac access.

## Cause analysis

The old `FAIL focus` has two possible causes. The trace ends before either check, so it cannot identify which happened. A nonzero exit would have produced `FAIL launch`, not `FAIL focus`.

- `--machine other` with a verified responder reads State and prints the refusal before it can call `launcher::focus` (`crates/docket-cli/src/ui.rs:204–232`). State returns a snapshot (`crates/docket-window/src/control.rs:786`). Neither path requests activation or changes the window count. A separate change or a different probe reading is possible. `focus-after-machine` now reports the observed front app category and visible count, or `gone`. Even `front=other visible=1` fails if the other process changed.
- Plain reuse is silent on confirmed activation. By design it prints `A docket window is already open.` with exit 0 if activation is not confirmed. On Mac this includes an osascript failure, refused activation, or failure to observe the responder PID frontmost during 20 checks at 50 ms intervals (`crates/docket-platform/src/launcher.rs:111–144`). A separate contention path with no responder and no claim prints `A docket window is already opening.`
- Claim, discovery, socket, invalid reply or stdout errors can yield nonzero exit. `reuse-output` now reports `exit N` for that call only, otherwise the first 80 characters of unexpected stripped stdout.

Recommendation: keep both the CLI fallback required by `docs/specs/macos.md:109` and the strict check. Reporting an existing window is not evidence that focus succeeded. No clear product defect yet. The Mac coordinator should rerun `scripts/mac/check-launch.sh` at this change. If the fallback appears, investigate activation and its PID confirmation separately.

## Evidence and review notes

Against `7610092cadc20649669ce9eaf7d1f13ebfbe4db0`, in session. No Critical or Important findings.

- Standards: reused `describe`, kept error handling local, no new dependencies. `git diff --check` clean. Main checkout `docket check` valid, no errors; unrelated claimed-ticket warning.
- Spec: fake probe and CLI reproduced `focus` for both branches and an escaping CalledProcessError before the fixes. `python3 -m unittest discover -s scripts/mac -p test_launch.py` passed all 7 tests after. Original PID, visibility, refusal, silent success and subsequent frontmost checks unchanged. Native behavior unverified.
- Risk: no persistence, wire, public API, shared config or concurrency changes. No extra samples or retries. Only the check's failure text changes; no stderr or raw probe PIDs printed.

## Final gate

`nice -n 19 env CARGO_BUILD_JOBS=3 RUST_TEST_THREADS=3 scripts/gate.sh` exited 0 on Linux. Final output excerpt:

```text
advisories ok, bans ok, licenses ok, sources ok
lint floor ok (68 entries, 6 crates)
test tests::platform_names_stay_in_platform ... ok
text guard ok (1013 tests, 0 expectations)
Ran 10 tests in 0.281s
OK
Ran 23 tests in 0.005s
OK
```
