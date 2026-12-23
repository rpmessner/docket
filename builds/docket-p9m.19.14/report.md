# docket-p9m.19.14 build report

## Changes

- `fbd33ba61f03461be652b396165618e2991976cd` — Use complete forge file lists for open pull collision claims. When local Git cannot produce the pinned diff, the CLI and window use the file list from the same open-PR read as the pins. Missing or truncated lists and renames whose old path is unavailable stay unknown. No new forge call or journal field.
- `293088851fb11535dc579bfafc8180cff61d6812` — Apply owner decision `docket-q-98bfa5d04f8c8b4a`. Exclude paths under `tickets/` and `builds/` from build and PR collision checks, without mistaking incomplete evidence for an empty footprint. A verified records-only pull no longer blocks a new build with unknown paths. Code overlap still blocks. The collision spec cites the decision.

Neither commit changes merge approval, review pickup policy, or docket-p9m.19.15. The worktree is clean. Nothing was pushed or deployed.

## Evidence

- Red (forge fallback): `cargo test -p docket-cli --no-default-features --locked --test slots a_forge_only_records_pull_does_not_block_a_disjoint_code_build` failed before the fallback: `next: []`, no grant, `UnknownFootprint { candidate: false, blockers: [#425] }`. It passed after the fallback.
- Red (policy): `cargo test -p docket-cli --no-default-features --locked --test slots a_records_pull` failed both regressions on the forge-only commit. The prose-only candidate reproduced Foreman's `candidate: true` refusal, and the explicit `tickets/` overlap got `ExactOverlap`. Both passed after the policy change. The same fixtures also check a `builds/` overlap and that a granted records-only scope is complete and empty.
- `cargo test -p docket-cli --no-default-features --locked --test slots`: 76 passed. This includes the exact code blocker, unreadable PR evidence, and the stopped-build fixture that still claims committed, staged, unstaged, untracked, and declared non-record paths.
- `cargo test -p docket-core --locked --test collision`: 5 passed. The focused model passed all 14 tests with its normal workspace bounds. Three temporary seeded mutations, run with the focused debug model, reproduced the expected first-read double grant, seven-step handoff gap, and eight-step stale redemption. All mutations were removed before the exhaustive gate; `slots/reading.rs` has no diff.
- Main-checkout `docket check`: valid, no errors; existing work-queue warnings.

## Review notes

- **Standards:** Reviewed both commits against `789724f366defaddba99ff5bf38ef57c21681bc4`. The first workspace gate caught untyped JSON and lint violations on an earlier head; replaced those with typed optional evidence and explicit conversion. Final format and workspace lint gates passed. No open findings.
- **Spec:** Verified the original refusal at the `capacity --json` seam, exact code overlap, record-only overlaps in both trees, and the unknown result when the forge list cannot prove all paths. Updated the existing stopped-build expectation for the owner-approved records exception and left non-record coverage intact. No open findings.
- **Risk:** The safety condition is that only a verified complete list can reduce a PR claim. Absent, short, and rename-without-source lists still block through the actual CLI. The unchanged journal format can still replay old paths; grant recheck compares non-record scope and preserves the completeness bit. Worktree cleanliness still checks all edits for launch and handoff. No live test against Foreman or GitHub; the incident was reproduced using the fake forge and Herdr. No UI preview was needed.

## Final gates

`closeout.py gate docket-p9m.19.14` ran these in order from the main checkout, targeting the clean worktree at `293088851fb11535dc579bfafc8180cff61d6812`:

1. `env CARGO_BUILD_JOBS=3 RUST_TEST_THREADS=3 timeout 900 bash .agents/skills/verify-collisions/verify-collisions.sh` — exit 0.
2. `nice -n 19 env CARGO_BUILD_JOBS=3 RUST_TEST_THREADS=3 scripts/gate.sh` — exit 0.

Receipt: `builds/docket-p9m.19.14/gates.json`.

```text
check_gate docket-p9m.19.14: ok
gates fix/docket-p9m.19.14-records-footprint: ok
```

Herdr command terminals (all exited): `t6x5`, `t6x7`, `t6x9`, `t6xb`, `t6xc`, `t6yn`, `t6yp`, `t6yt`, `t6yw`, `t6yy`, `t6z2`, `t6z3`, `t6z5`, `t6z7`, `t6z9`. No child agents or previews.
