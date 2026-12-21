# docket-p9m.20: Explain typed merge requirements

## Changed

`docket_core::pull::receipt::Store::merge_evaluation` returns the pull URL, exact head, project type, typed-route explanation, and final merge verdict. It uses the same evaluator as `merge_verdict`. It adds no CLI field, command, wire version, window behavior, or approval write.

The explanation separates unmet gate or review evidence from unreadable checks. Carried review counts when the verdict accepts it. `ProtectedPath` and `OneWay` are confirmed refusals; missing policy or metadata cannot produce either by itself. Production, unknown project type, unavailable factory policy, and typed policy that did not run are distinct. Only the final `verdict` says whether this head is allowed, and by which route.

For docket-sux: use the Rust result for the displayed URL and head only. Pass head-matched live metadata or mark it unreadable. Use the final verdict for authorization and separate restrictions, then use the typed result for chips. Do not derive chips from v1 `missing` or `stale`. The window reader and its screenshots remain docket-sux work.

## Evidence

- **RED:** `timeout 600 nice -n 19 env CARGO_BUILD_JOBS=3 RUST_TEST_THREADS=3 /usr/sbin/mise exec -- cargo test -p docket-core --lib --locked explanation_tests` failed all seven initial tests with the stub. The literal verdict assertions held; the stub returned `NotEvaluated` or `Unknown` instead of the expected explanation.
- **GREEN:** 11 explanation tests passed, comparing `merge_evaluation().verdict` with `merge_verdict` for the same inputs and checking literal outcomes. Cases cover Personal with two, one, and zero unmet requirements; Prototyping without gate evidence; protected renames and one-way changes; unreadable checks, unavailable policy and metadata; Production; a moved head; an exact owner approval; carried review; and release preflight. The core library run passed 233 tests. The registry test distinguishes a readable missing type (Production) from invalid or unreadable settings.
- The diff against `40833877aa09603d4933ec455ff2bb578aa23583` leaves `crates/docket-cli`, `crates/docket-window`, `crates/docket-core/tests`, and `crates/docket-core/src/pull/merge_types/tests.rs` byte-for-byte unchanged. All 49 CLI receipt tests passed, including the exact v1 JSON and the p9m.16 check-entry cases.
- `python3 -B -m unittest discover -s .agents/skills/verify-merge`: 4 passed. The repo's `verify-merge.py` with the local dotfiles and Pi guards exited 0: 10,080 linked states, 9,072 records states, 79 receipt cases, and 5 carry cases with zero mismatches; 441 file sets and 137 command checks with zero discrepancies.
- `docket check` in the main checkout: valid, zero errors; unrelated work-branch and uncommitted-ticket warnings.

## Review

**Standards:** Fixed one finding: the fixture belongs in `receipt/store/tests.rs`, the filename the existing forge boundary recognizes for hosted test data. The first gate caught the wrong filename; the focused boundary test and final gate passed with the rename. No new lifecycle or policy machine. The Model the Domain principle shaped the explicit requirement and applicability states instead of a second evaluator or separate approval flag. No open Critical or Important findings.

**Spec:** All ticket cases covered; no UI change. The picked Inline requirements layout is intentionally not wired or rendered here. No open Critical or Important findings.

**Risk:** The old and new APIs share the verdict path. The explanation can read metadata before a gate passes to report a confirmed change refusal; the legacy reader keeps its lazy path. Neither the new diagnostics nor successful typed requirements can override release preflight, linked freshness, blockers, or the final verdict. Runtime agreement tests and the unchanged receipt and guard suites exercise that contract. No live GitHub or window validation was needed for this core-only ticket. Coordination note: p9m.21 overlaps `Store::load_type_policy`; preserve type reporting independently of whether factory policy loads.

## Final gate

Passing HEAD: `2cbc5b58afb9e1ad25015a5390dcfa63c88ea30e` (implementation `ed310081`, fixture-path follow-up `2cbc5b58`). Cached integration tip was already the base; no fetch or merge needed. Worktree clean.

```sh
cd ~/dev/utils/docket
timeout 6000 python3 ~/dev/utils/skills/skills/dispatch/scripts/closeout.py gate docket-p9m.20 --gate-timeout 5400 --gate 'nice -n 19 env CARGO_BUILD_JOBS=3 RUST_TEST_THREADS=3 scripts/gate.sh'
```

Ordered recorded gate list: `nice -n 19 env CARGO_BUILD_JOBS=3 RUST_TEST_THREADS=3 scripts/gate.sh` (exit 0). Output: `check_gate docket-p9m.20: ok` and `gates feat/docket-p9m.20-verdict-explain: ok`. Receipt: `builds/docket-p9m.20/gates.json` in the main checkout.

No agents, windows, or preview started. Finished command terminals for coordinator retirement: `t4t3`, `t4tf`, `t4tp`, `t4v1`.
