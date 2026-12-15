# docket-dpw — ready for coordinator review

Commit `57cd5b9e7a2c9e516939f0a12a6d00321f28929a` on `feat/docket-dpw-work-branch-remote`. Reviewed against `eeeefc11849af2fe92570869cc8eb4d13b2c4b0b`. Worktree clean; `git diff --check` clean. No scratch terminals or windows.

**Main tolerates the key.** Inspected `origin/main` at `f540d6c737802df2c8f1a4046bb102120f7c8c10`: `crates/docket-core/src/config.rs` deserializes TOML into a Serde Config without `deny_unknown_fields`. It ignores `work_branch`. The cached main file still lacks the key. Coordinator owns the one-line PR to main.

`branch` reads only `work_branch` from the cached default branch. An empty Git listing means unset. An unreadable blob, invalid TOML or missing target names `origin/<default>:docket.toml` and exits 2. Updated help, skill, README and spec. Left this branch's docket.toml intact.

## Evidence and review

- Standards — ready. Reused checkout Git environment; no new dependency, workflow state or protected changes. No open findings.
- Spec — ready. First regression test returned trunk instead of team/next before the fix. Updated the old refusal fixtures to put the setting on the remote. All nine CLI branch tests passed with local bare origins, including offline, linked, detached, edited and feature-only cases, missing file/key, corrupt or malformed config and missing refs/origin. No open findings.
- Risk — ready. Git lazy fetch disabled for object reads. The listing pins the blob ID across concurrent ref updates. Same JSON and exit codes. Scratch `ls --json` with no origin and a work branch still rejected an invalid local prefix (2) and returned [] with a valid prefix (0). No open findings.

`docket check` in main: valid, zero errors, eight unrelated claimed-ticket warnings.

## Try it

From this worktree run `target/debug/docket branch --json`. The gate binary returned `{"work_branch":"main","default_branch":"main"}` in both this worktree and the main checkout despite the local split-desk setting. After the setting merges and origin is fetched, expect the integration branch as work_branch. CLI only; no preview or recording.

## Final gate

`CARGO_BUILD_JOBS=4 RUST_TEST_THREADS=4 nice -n 19 scripts/gate.sh` exited 0. Full log `target/dpw-gate.log` in this worktree. Tests printed missing evidence and missing recommendation warnings.

```text
advisories ok, bans ok, licenses ok, sources ok
lint floor ok (68 entries, 6 crates)
crates/docket-platform/tests/boundary.rs: OK
test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.06s
text guard ok (734 tests, 0 expectations)
..........
----------------------------------------------------------------------
Ran 10 tests in 0.241s

OK
```

## Not verified

No live fetch, post-merge run, older binary build, Mac CI, installation or publication. Gate covers the assigned base, not subsequent integration commits. Coordinator owns integration and ticket close.
