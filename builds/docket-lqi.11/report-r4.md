# docket-lqi.11 — integration merge

Merged `origin/feat/docket-dnc.37.3-split-desk` into `feat/docket-lqi.11-mac-routing` as `16443dd99f7891787492e58355aa32dc807c63c1`. Parents: `0d3964d2` and `d7c6b386`. Clean worktree; no push, Mac access or child terminals.

Only `docs/specs/macos.md` M9 conflicted. Kept the forge rule (deduplicate inherited PATH, system defaults if unset, append missing Homebrew paths without a shell) and the Herdr rule (inherited PATH, user link directory, both Homebrew paths, preserve launcher prefix, probe core and app separately). No manual source changes.

## Evidence and review

- Standards: `git diff d7c6b386...HEAD --check` clean; main `docket check` valid, no errors, three warnings.
- Spec: reviewed the combined M9 diff against both parents. Both child policies remain distinct.
- Risk: integrated Linux gate passed including CLI contracts, coordinator controls and both step-after-move tests. No open merge finding. Coordinator reported macOS CI 49981741005 passed on the pre-merge head; native CI on the merge commit not verified here. No additional interactive checks requested.

## Final gate

`nice -n 19 env CARGO_BUILD_JOBS=3 RUST_TEST_THREADS=3 scripts/gate.sh` exited 0 on the merged tree. Log `/tmp/docket-lqi11-r4-gate.log`. Missing evidence/recommendation warnings are CLI fixture output.

```text
advisories ok, bans ok, licenses ok, sources ok
lint floor ok (68 entries, 6 crates)
crates/docket-platform/tests/boundary.rs: OK
text guard ok (1068 tests, 0 expectations)
Ran 10 tests in 0.297s
OK
Ran 23 tests in 0.005s
OK
```
