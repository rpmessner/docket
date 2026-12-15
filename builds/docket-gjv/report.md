# docket-gjv — default window test threads

Commit `ccf75e2329aa508cfd961c2c8af6013011db70b0` on `fix/docket-gjv-text-file-busy` removes only the thread-limit advice in `docs/coordinator.md:48`. The actual fix, `971689c` (docket-dnc.43), is already in base `1904e49e6443b505d673bfee2fac018b889a998f`. No test or product code changes remain.

## Evidence

The unchanged base did **not** reproduce the failure. With coordinator approval I temporarily restored the pre-971689c `tempdir()` and `fs::copy` for the renamed runner, then restored the base exactly (`git diff --exit-code` before rebuilding). The scripts and their callers stayed unchanged.

- Base, t1gc: 20/20 complete suites passed, 269 tests each, 0 ETXTBSY.
- Temporary copy, t1gd: 6/20 `coordinator_controls` failures, all at the runner's `.output().expect("run")` (`wake.rs:124` in that variant): `run: Os { code: 26, kind: ExecutableFileBusy, message: "Text file busy" }`. 13/20 suites passed overall. Two runs (one overlapping) also hit `pulls::tests::gh_failures_are_bounded_and_redacted` at `pulls/tests.rs:338`: the 300 ms fixture returned `GitHub timed out` instead of `Sign in with gh auth login`.
- Restored base, t1gm: 15/15 completed suites passed, 0 ETXTBSY. Coordinator stopped the loop at load 77: 3 runs interrupted, 2 not started. No further load generated. Logs in worktree `target/gjv-{base,copy,after}.log`.

Historical command only; **do not repeat on the shared machine**. Default test threads, three concurrent processes:

```sh
cargo test --locked -p docket-window --lib --no-run
bin=$(find "$PWD/target/debug" -type f -executable -name 'docket_window-*')
cd crates/docket-window
seq 20 | xargs -P 3 -I@ "$bin" --quiet
```

The failing exec targets `running docket/docket`, not `hc`, `gh` or `coordinator-start`. Each runner has a private directory. The copy opened the destination for writing; a concurrent spawn can inherit that writer until exec, keeping the inode busy after the copying thread closes it. The launch site and A/B results isolate the copied executable; the specific descriptor holder was not traced. `971689c` hard-links the running binary on its own filesystem, so no writer opens the destination. No equivalent product runner copy found.

## Gate

After restoration, before the docs-only edit, t1gx ran `nice -n 19 env CARGO_BUILD_JOBS=4 scripts/gate.sh` once, default test threads, exit 0. Full output: `target/gjv-gate.log`. Excerpts:

```text
test input_tests::wake::coordinator_controls ... ok
test pulls::tests::gh_failures_are_bounded_and_redacted ... ok
test result: ok. 269 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 8.08s
advisories ok, bans ok, licenses ok, sources ok
lint floor ok (68 entries, 6 crates)
text guard ok (447 tests, 0 expectations)
..........
----------------------------------------------------------------------
Ran 10 tests in 0.265s

OK
```

## Standards

Ready. No findings. Reviewed `1904e49...HEAD`: one docs hunk, no protected files. Diff check, commit hook and main-checkout `docket check` passed (unrelated stale Go marks and claimed-ticket warning).

## Spec

Ready under coordinator's revised criteria. No findings. The default gate instruction remains; the stale workaround is gone. Failure counts are from the temporary reversal, not the already-fixed base.

## Risk

Ready. No findings in the diff. Default concurrency passed the real gate and all completed hard-link suites. No runtime/config changes. Separate GitHub fixture timeout under extreme load is outside scope; consider follow-up if it recurs. No further stress runs recommended.

## Remaining

Coordinator verification, publication and ticket closure. Ticket left in progress. Pre-existing untracked `tickets/docket-gjv.md` untouched. Terminals t1g9 (compile), t1gc, t1gd, t1gm (stopped by coordinator), t1gx all finished; no windows or services launched.
