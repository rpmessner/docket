# docket-nwi.46: Main tip merge

Merged `7a422b75ccd0770afece2a6110f3cbfde73ea1b8` into the PR branch. The worktree is clean at `ecf568dfbfcfee51e678dce0bee43259daa7871b`. Nothing was pushed.

- `20de36df`: Kept owner-stop observation and main's grant-lapse collection in `crates/docket-core/src/slots/reading.rs`. In `crates/docket-core/src/slots/history.rs`, an `OwnerPaused` line does not reset the lapse counts; only a fresh `Started` does.
- `dd78a4a2`: Extracted waiting-job selection to keep `rank_and_report` within the Clippy length limit.
- `ecf568df`: Stored the paused list as a boxed slice to keep the window's `SlotReading` within the variant size limit. No change to window code or JSON output in this round.

**Contract for docket-nwi.47:** `docket capacity --json` adds optional `paused: string[]`, a sorted machine-wide list of tickets whose owner stop holds no slot. The key is omitted when empty or unranked. `slots_paused` is unchanged. The slot journal adds `event: "owner_paused"`; the existing hold link is `waits_on: instruction:<id>`. No hold field was added.

## Evidence

- Reproduced the Git conflict on the pinned main tip. The first compile also found that main's new `GrantLapses::read` did not handle `OwnerPaused`.
- `cargo test -p docket-core --lib --locked grants_that_lapsed_since_each_projects_last_start` failed when seeded so `OwnerPaused` reset the project count (`Harbor stall` missing). It passed after restoring the no-op arm and passed again in the workspace gate. The original owner-stop red cases are in `report.md`.
- At final HEAD, the workspace run passed all 104 slot tests and 33 stalled tests. The collision verifier, formatting, and all-targets/all-features Clippy with warnings denied also passed. `docket check` reported no validation errors.

## Review notes

- **Standards:** Fixed both merge-induced Clippy findings without suppressions or protected-file changes. The ticket diff against the merged main parent passes `git diff --check`. The supplied older base also includes two whitespace warnings in records inherited from main; those are out of scope.
- **Spec:** The CLI fixtures cover freeing a slot for the next ticket, ordered and capacity-limited resume, unchanged dependency holds, and working or unknown terminals retaining their slots. Main's grant-lapse tests still pass. Window presentation is out of scope.
- **Risk:** `an_owner_stop_releases_capacity_but_not_unpublished_paths` passes at final HEAD: disjoint work gets the freed slot, but the paused build's unpublished edits still block the overlapping ticket. The exhaustive search passes its existing no-hold bounds. No real build was stopped; mixed-version journal replay was not exercised. Older readers skip `owner_paused` and will not auto-requeue from it.

## Final gate

Ran from the main checkout in Herdr `t7j1`, against `ecf568dfbfcfee51e678dce0bee43259daa7871b`:

```sh
timeout 7500 python3 ~/.agents/skills/dispatch/scripts/closeout.py gate docket-nwi.46 --gate-timeout 7200 --gate 'env CARGO_BUILD_JOBS=3 RUST_TEST_THREADS=3 timeout 900 bash .agents/skills/verify-collisions/verify-collisions.sh' --gate 'nice -n 19 env CARGO_BUILD_JOBS=3 RUST_TEST_THREADS=3 scripts/gate.sh'
```

The collision command exited 0. The workspace command exited 101 at `cargo test`: 1,103 window tests passed, and only the two failures the coordinator identified on pinned main remained. Neither test was changed in this round; docket-p9m.25 owns the fixes.

```text
check_gate docket-nwi.46: ok
test input_tests::pull_buttons::fitted::pull_card_ends_one_padding_below_its_content ... FAILED
test input_tests::wake::send_back::send_back_reaches_local_coordinator_when_an_unrelated_terminal_exits ... FAILED
```

Log: `~/dev/utils/docket/builds/docket-nwi.46/gate-fail-4.log`. No passing final receipt was produced. The workspace gate stopped before dependency, lint-floor, text-guard, and Python checks. A green full gate remains pending the main fix.

No interactive test sessions, previews, or windows were started. Command terminals `t7f9`, `t7fd`, `t7fn`, `t7fp`, `t7fr`, `t7h4`, `t7h7`, `t7hz`, and `t7j1` have exited.
