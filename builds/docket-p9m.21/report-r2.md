# docket-p9m.21 — integration merge round

Merged cached integration tip `ebe4d3b20402744dcef79e12fafaed24ce04b3e9` (#490, includes #489) into PR #473’s branch at `5dbdbda6f07555b6556558887ddea5182f304887`. First parent: `f98c11db210b1952cf3ebaa67ede5661fee0229c`. No rebase, fetch, or push. Worktree is clean.

## Conflict resolutions

- `crates/docket-core/src/config.rs`: kept integration’s `ProjectMergeSettings` and its test. An unambiguous registered row without `type` still defaults to production; malformed protected paths leave a readable type but no usable policy.
- `crates/docket-core/src/pull/receipt.rs`: kept integration’s explanation exports, including `RowExplanation`, and this branch’s separate `ReviewRouting` export. The pull verdict’s JSON v1 is unchanged.
- `crates/docket-core/src/pull/receipt/store.rs`: kept integration’s evaluator and explanation, replacing its duplicate factory lookup with this branch’s shared loader. The pre-PR read consumes `ProjectMergeSettings`; unreadable protected paths give no review route, rather than being treated as an empty list. The verdict still excludes production from typed approval and requires factory permission for any other typed approval. The accompanying store test fixture now loads through `FactoryPolicy` too. No changes to stage evidence or carry rules in this merge.

## Dispatch contract

From the project checkout, run `docket repo review-routing --json`. The lookup does not query a pull request, fetch, or write settings. It returns exactly `project_type` (string or null) and `needs_review` (boolean or null).

| Case | Example result |
| --- | --- |
| Prototyping | `{"project_type":"prototyping","needs_review":false}` |
| Personal | `{"project_type":"personal","needs_review":true}` |
| Production, including a registered row without `type` | `{"project_type":"production","needs_review":true}` |
| Unknown or unreadable project type | `{"project_type":null,"needs_review":null}` |
| Known type, unavailable policy | `{"project_type":"prototyping","needs_review":null}` |

Use only a literal `false` to skip review. This read is not a merge verdict. The `build → publish` verdict test confirms that p9m.16’s existing reader already accepts the passing gate check at the pushed head; the stage move alone, a latest failing gate, and the same pass without review on a personal project all refuse.

## Evidence and review

- **RED (round 1):** `cargo test -p docket-cli --no-default-features --locked --test receipt review_routing` returned two nulls with the stub. The registered-row case also failed before adding the production default. `build_to_publish` passed on the existing reader before any implementation change. See `report.md` for the original loop.
- **GREEN (this round):** `timeout 600 nice -n 19 env CARGO_BUILD_JOBS=3 RUST_TEST_THREADS=3 /usr/sbin/mise exec -- cargo test -p docket-cli --no-default-features --locked --test receipt` passed 54/54 on the resolved tree. `cargo fmt --all --check` and `git diff --cached --check` passed. `docket check` in the main checkout returned `valid: true` with unrelated warnings.
- **Standards:** Reviewed the change against the brief base `40833877aa09603d4933ec455ff2bb578aa23583`, separating inherited changes by comparing to the new integration parent. Fixed the conflicting imports, re-exports, and test fixture loader. Registry validation stays at the boundary; no new lifecycle, lint exceptions, or writes. No open findings.
- **Spec:** Shared cached factory rules drive the pre-PR lookup and typed verdict. The no-PR test checks that `gh` was not called; the skip-review test checks the exact head and both negative cases. No open findings. No visual change or captures.
- **Risk:** Proof level 4. Real Git refs plus CLI fixtures show that changing only the working-tree factory does nothing, changing the cached ref affects both callers, and losing that ref does not approve. The unchanged production JSON and personal verdict assertions passed. No open findings. Live GitHub merge and dispatch stage wiring were not exercised; the latter belongs to sk-zss.4.

## Final gate

Ran from `~/dev/utils/docket` in Herdr terminal `t582`. Per the coordinator’s update, #490 is included and no extra Herdr isolation was needed. First run exited 0; no retry.

```sh
timeout 3600 python3 ~/.agents/skills/dispatch/scripts/closeout.py gate docket-p9m.21 --gate 'nice -n 19 env CARGO_BUILD_JOBS=3 RUST_TEST_THREADS=3 scripts/gate.sh'
```

```text
check_gate docket-p9m.21: ok
gates feat/docket-p9m.21-proto-route: ok
```

`gates.json` records the one listed command at exit 0, on `5dbdbda6f07555b6556558887ddea5182f304887` against `ebe4d3b20402744dcef79e12fafaed24ce04b3e9`. No remaining build work. No child agents, previews, or scratch windows. Finished command terminals: `t57y`, `t582`.
