# docket-v4f — ready for coordinator review

Branch `fix/docket-v4f-dead-coordinator-fallback`, HEAD `f10c7b1`. Commits: `9497625` routing, output, tests and docs; `991a45f` merged `origin/feat/docket-dnc.37.3-split-desk` (ea9ef12) cleanly; `750ab6f` reuse the check snapshot; `f10c7b1` lint and format.

A sole labeled repo terminal that cannot receive notices no longer blocks a reachable global coordinator. Without one the original unreachable reason remains. Parking still wins. The warning appears in coordinator text and JSON, check warnings and the window coordinator line. README and spec decision 43 describe it.

**Skills handoff — only JSON addition:** optional checkout-level `warning` string on `covered` in this fallback only. Example: `{"source":"covered","global_address":"t1","warning":"t5 cannot receive notices. Remove its role=coordinator label."}`. No `address`. Ordinary coverage omits `warning`. Check uses its existing `warnings` array. No skills edits.

## Try it

From `/home/rpmessner/dev/utils/docket-deadcoordinator`:

```sh
nice -n 19 env CARGO_BUILD_JOBS=4 RUST_TEST_THREADS=4 cargo test -p docket-cli --no-default-features --locked --test coordinator blocked_coordinator
```

Expect one passing test. It runs the CLI against a temporary repo and fake hc with blocked t5 and live global t1, checks the example values above and verifies the same warning in text and check output. No browser, preview, database or recording applies.

## Evidence

Before the fix this CLI test got `unreachable` / `The coordinator cannot receive notices` (exit 101); the core `blocked_coordinator` test got `None` instead of `Some("t1")` (101). Both passed after the fix. Focused runs: 5 core coordinator tests and 3 CLI routing tests passed. Main checkout `docket check`: valid, no errors, unrelated `docket-lqi.2: claimed, nothing running` warning.

## Standards

Fixed a redundant Herdr scan by using `Route::warning` with check's existing snapshot. Fixed rustfmt and Clippy wildcard match findings from the initial gate attempts. No open findings. The required upstream merge alone brought the macOS Cargo and prose changes.

## Spec

No open findings against docket-v4f. Tests cover global delivery address, absence of repo focus, no global, parked precedence and warning output even without pending work. No live desktop or visual layout verification; the window text change was compiled and covered by the workspace gate, not manually inspected.

## Risk

Reviewed against 68ab017d58866f901ab37867f985d455f2f91b4b. No open findings. The core test proves `address()` returns t1 but `own_address()` returns None. Existing CLI cases still pass for ordinary coverage, own, config and ambiguity. Rust constructors of `Route::Covered` need the new optional field; workspace callers compiled. No persisted data or merge policy changes. Far machines and upstream macOS rendering were outside review scope.

## Final gate

`nice -n 19 env CARGO_BUILD_JOBS=4 RUST_TEST_THREADS=4 scripts/gate.sh` exited 0. Full output: `/tmp/docket-v4f-gate.8zhrRj`.

```text
advisories ok, bans ok, licenses ok, sources ok
lint floor ok (68 entries, 6 crates)
crates/docket-platform/tests/boundary.rs: OK
text guard ok (536 tests, 0 expectations)
Ran 10 tests in 0.281s
OK
```

Remaining: coordinator publication and ticket close-out. No scratch terminals or windows started. The pre-existing unstaged `tickets/docket-v4f.md` deferred → open change in the build checkout was left untouched. Main ticket claimed via docket. No push or PR.
