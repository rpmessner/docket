# docket-2ht.5 — paired components

Implementation committed on `feat/docket-2ht.5-paired-components`. **Gate not green:** one inherited window test failed. Per t1fx, report now and sync after docket-v2q.6 merges, before publishing. No push, PR, child terminals or scratch windows.

## Changes

- `dfb928625edab9c13a15251a2ae07b15d5ad4379`: versioned root `paired.json`, `scripts/paired.py` implementing the updater's `stage`/`verify` adapter, and fake Git repositories in `scripts/updater_checks.py`. The verified docket commit selects exact files and capabilities by role. The viewer needs no skills. The generation includes a private copy of the declaration and resolved pins covered by the existing inventory. The same selector switches or restores the CLI, tasks and skills. The adapter compares observed paths and capabilities with that generation and checks live guard compatibility against its CLI. It uses existing Fork and Hook blockers, not new UI.
- `29d9c5d695452193604d7c69216079b48f1924e4`: reject nested sources and wait on behaviorally incompatible ports. Added regression coverage.
- `e0616799834a27feadbb4a417d245fa5a6b6b022`: authorized cherry-pick of `afe326b8` after the first gate failed on `design_grid` (106/100 lines). No other integration fix taken.

## Evidence and final gate

`nice -n 19 env CARGO_BUILD_JOBS=3 RUST_TEST_THREADS=3 /usr/sbin/mise exec -- cargo test -p docket-cli --no-default-features --locked --test updater` at HEAD: `Ran 15 tests ... OK`; `tests::local_rollout ... ok`. Six new integration cases exercise staging from pinned blobs despite newer HEAD, no independent rollout, failed relaunch and restoration, viewer scope and invalid declarations, missing/unfinished/incompatible fork ports then recovery, hook incompatibility at click then recovery, stale lookup, old launcher and nested source rejection. Fake repos and probes only. `git diff --check` clean. Main checkout `docket check`: valid, no errors, unrelated claimed-ticket warnings.

`nice -n 19 env CARGO_BUILD_JOBS=3 RUST_TEST_THREADS=3 scripts/gate.sh` exited 101 after fmt, clippy and the updater tests passed. Final failing suite output (`/tmp/docket-2ht5-final.log`):

```text
input_tests::design::grid::far_named_grid
crates/docket-window/src/input_tests.rs:126:28: missing Paired
test result: FAILED. 668 passed; 1 failed; 0 ignored; 0 measured; 0 filtered out
error: test failed, to rerun pass `-p docket-window --lib`
```

Ran remaining gate steps separately: cargo deny advisories/bans/licenses/sources ok; lint floor ok (68 entries, 6 crates); text guard ok (1118 tests, 0 expectations); Python 10 tests OK; Mac installer 29 tests OK. Did not run Python 3.9.

## Review notes

Against `ac1b6f240e9329a94e3ca6212b2882e5fe418512`, in-session:

- Standards: existing Rust updater table still owns all transitions, retries and rollback. Removed unused import. No open standards findings.
- Spec: fixed incompatible reviewed fork lookup returning Retry instead of Waiting/Fork. Regression failed before the fix and passed afterward. No open adapter findings. Real component qualification is deferred by agreement below.
- Risk: Git accepted a subdirectory as the configured source and selected same-named files beneath it. Reproduced `Current` instead of `Retry`; now requires empty repository prefix. Both regressions and the previous-generation recovery test passed. Only the isolated generation is written; no checkout of fork content into shared paths. External probe fidelity remains unverified.

## Remaining integration

As agreed with t1fx, both pins are **null** until joint qualification. They fail closed; this is not a live rollout. Skills must confirm the isolated `skills/dispatch/scripts/coordinator-start` helper, prompt and skill file list and supply effective lookup/capability reporting. Dotfiles must supply the isolated docket:install and prerequisite files and exact live JSON guard probe. Adjust provisional file names and capabilities at the trial and pin tested full commits. Enrollment must pass trusted local roots, role, explicit work mode, stable owner-reviewed merged port mappings for retained revisions, and real lookup/guard probes to `paired.Components` as the updater's components argument. No real forks, hooks, Mac enrollment, private status transport or production install route exercised. Re-run full gate after the inherited grid fix lands.
