## Summary

`docket pull show URL --json` now returns `approved_at` from the validated receipt for the live open head, or `null` on every refusal. Version 1 and the five existing fields retain their meanings. Updated CLI help, `--skill`, the pull approval contract and tests. Commit `d402bb7b6492dcfdc26cd2e2797addbf9700a4de` on `feat/docket-qd0-approved-at`.

## Evidence

- Three CLI cases failed on the omitted key before implementation and passed after: exact head in both stores, stale head, and unreviewed pull. A later timestamp on another head loses to the live head; `01:00:00.123+01:00` becomes `00:00:00.123Z`. The refusal helper checks explicit null alongside the exact key set.
- Focused `receipt` and `help`: 23 passed. Main checkout `docket check`: valid, no errors, unrelated claim warnings.
- After correcting rustfmt layout, `nice -n 19 env CARGO_BUILD_JOBS=3 RUST_TEST_THREADS=3 scripts/gate.sh` exited 0. Final output:

```text
advisories ok, bans ok, licenses ok, sources ok
lint floor ok (68 entries, 6 crates)
crates/docket-platform/tests/boundary.rs: OK
text guard ok (1049 tests, 0 expectations)
Ran 10 tests in 0.294s
OK
Ran 23 tests in 0.005s
OK
```

## Merge Danger

**Wait for dot-td7 before merging.** `dotfiles/agents/claude-hooks/merge-approval.py:62` (`require_approval`) checks exact set equality against `{version, pull, head, approved, reason}`. A sixth key currently refuses every merge. During cutover accept that exact set or that set plus `approved_at` (RFC 3339 Z or offset, fractional seconds allowed, or null). Preserve the integer version 1, exact URL, true approval, owner_approved reason and matching head pin checks. A timestamp is not authorization.

## Review notes

Reviewed against `ae26861516cef16de0510fc1a3493e22f52cee38`.

- Standards: no open findings. One receipt scan retains the parsed timestamp; no extra reads, writes, dependencies or lint exceptions.
- Spec: no open findings. Existing verdicts, display selection, records and window behavior unchanged. The contract lives in `docs/specs/pull-approval.md`, linked from `docs/specs/docket.md`.
- Risk: important external compatibility issue above, assigned to coordinator. This touches the merge guard's JSON input, not the question approval model or merge policy covered by `verify-merge`. No separate formal verification, live GitHub merge or external guard integration test run. No child terminals or windows started.
