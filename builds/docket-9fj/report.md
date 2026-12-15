# docket-9fj — ready for coordinator review

Added a tracked, optional top-level `work_branch` in `docket.toml`, set it for docket, and documented the read in CLI help, `skill.txt` and README. No window or machine config changes.

## Try it

From `/home/rpmessner/dev/utils/docket-workbranch`, using the gate-built binary:

```console
$ target/debug/docket branch --json
{"work_branch":"feat/docket-dnc.37.3-split-desk","default_branch":"main"}
```

## For skills

Run `docket branch --json` in the target checkout. Use `work_branch` as the PR base. Both values are short branch names. Without the setting `work_branch` equals `default_branch`, resolved from cached `origin/HEAD`. No fetch. Stop on nonzero exit; do not guess. Missing origin, absent or dangling default, invalid settings or missing exact cached work branch fail with stderr and no JSON. A missing configured target names `docket.toml` and the branch. A deleted branch remains visible until its cached ref is pruned.

## Evidence and review

Reviewed `9babb24f73a3c7a011eb3f41b845677c18737107...f220cd3` in this session.

- Standards: fixed Clippy error handling before committing. Reuses the config parser, checkout Git environment and JSON writer. No stateful workflow or protected file changes. No open findings.
- Spec: five CLI tests passed after red/green iterations with temporary repositories and local bare origins. Covered non-main default from a subdirectory, configured target with remote offline, local-only and inexact names, missing origin with leftover refs, and missing/dangling default even with a valid override. No gaps found.
- Risk: branch validation is scoped to the new command. In a scratch repo with `work_branch="retired"` and no remote, `branch --json` exited 2 while `ls --json` returned `[]` with exit 0. No open blockers. Cache freshness is intentionally outside this read.

`docket check` in main returned valid, no errors, unrelated claimed-ticket warnings. Worktree clean; `git diff --check` clean. No scratch terminals or windows started.

## Final gate

`CARGO_BUILD_JOBS=4 RUST_TEST_THREADS=4 nice -n 19 scripts/gate.sh` exited 0. Full log: `target/9fj-gate.log` in this worktree. Test output included missing-evidence and missing-recommendation warnings, no failed tests.

```text
advisories ok, bans ok, licenses ok, sources ok
lint floor ok (68 entries, 6 crates)
crates/docket-platform/tests/boundary.rs: OK
text guard ok (717 tests, 0 expectations)
..........
----------------------------------------------------------------------
Ran 10 tests in 0.282s

OK
```

## Not verified

No live remote check, skills sk-h7n integration, installation or publication. Gate ran against the assigned base, not later upstream commits. Coordinator owns integration and ticket close.

## Commits

- `732b9cdb469d7216568ec1676b2cc2c57fcc0859` — branch read, tests and docs
- `f220cd33788861bf22ee6947c2643302bfc89478` — select docket's split-desk integration branch
