# docket-dnc.30.6 — desktop notifications and coordinator routing

Ready for coordinator review on `feat/docket-dnc.30.6-desktop-notifications` in `docket-notify`. Clean worktree, hooks passed, no push. Base `61a704edc4a2b4f9c708cd2c8e7c51941c4bd67d`.

- `7a07a054b227455ca4e619c62fa5d21ca12cea6a` — platform notice and window policy, recording backend tests.
- `5d60fec0f3ceecfc02a7cbf7cdce28f24aa31cda` — per-checkout approval and answer routing, spec and `docket --skill`.
- `8bc1bb5544da376df0a6f95b8a98be56b12a3e92` — suppress the pull as well as the question when reopening an approval locally.

## Behavior

The session bus reported Quickshell, notification spec 1.2. GPUI already pulled in `notify-rust` 4.19 with its zbus backend. `docket-platform` now uses that existing package directly for Linux windows only. Cargo.lock adds one edge, no new package. The boundary test already covers `notify_rust`; no checksum or protected-file change.

The window applies its startup table on model install, question snapshots and pull completions. It counts only waiting items, finishes the summary after all initial pull attempts (including failures), and lets new questions through during those reads. Stable keys are question ID plus open revision, or pull URL. Seen keys stay local to the window. A focused matching list suppresses notices, other screens and inactive windows don't. Sends run on background workers, with failures reported on stderr rather than retrying.

```toml
repos = ["~/dev/docket", "~/dev/form-engine"]
coordinator = "t1"
notifications = true

[coordinators]
"~/dev/form-engine" = "t66"
```

Match the checkout path after home expansion. A repo entry overrides the global coordinator for window answers and approvals. A different coordinator gets a pointer, not private answer text. With neither setting, answers still go to the asker and approvals stay local. Top-level `notifications = false` disables desktop alerts only.

## Evidence

Scratch `harbor306`, PID 2988223 on workspace 15 silent, isolated runtime `/tmp/dnc306.IX7W6v8W/run`. Dashboard initially showed zero pulls. Asked via CLI and changed the gh stub without driving the UI. Stub read timestamps 1797190249 and 1797190309, exactly 60 seconds apart. Quickshell's own `history.json` filtered to this scratch summary showed these two rows (daemon listing instead of a screenshot of Ryan's desktop):

```text
1797190261.299  docket  urgency 1  docket · harbor306  Ship the harbor index?
1797190309.749  docket  urgency 1  docket · harbor306  #7 Rebuild the harbor index
```

The question was created at 19:31:01.254 UTC. Its private ask was absent. Closed the scratch process after matching its runtime and workspace. Final `hyprctl clients -j` and `/proc` check: only pre-existing PID 2944721, runtime `/run/user/1000`. No scratch window remains. Ryan's own visual check with a real question is outstanding; no real questions or approvals changed.

## Verification

`docket check`, `git diff --check 61a704e...HEAD`, CLI-only tests (63), and `scripts/gate.sh` passed. Final gate: 187 Rust test executions including the guard's boundary rerun, zero failures. Recording tests cover new questions and pulls, repeated reads, failure, startup, local reopen, active list versus other repo, and disable/re-enable. The isolated hc stub failed before routing and then recorded both sends to the override; model test checks global fallback. Gate tail:

```text
advisories ok, bans ok, licenses ok, sources ok
lint floor ok (68 entries, 6 crates)
crates/docket-platform/tests/boundary.rs: OK
test tests::platform_names_stay_in_platform ... ok
text guard ok (184 tests, 0 expectations)
Ran 9 tests in 0.232s
OK
```

## Standards

No outstanding findings. The table and effects stay in `alerts.rs`; the host call stays in `docket-platform`. No new lint exceptions. No exclusions.

## Spec

Review caught a previously approved pull becoming eligible when Ryan reopens its confirmation. The regression test received `#7 Rebuild index` before the last commit and no notice after it. No outstanding code findings. Ryan's visual acceptance is outside this build.

## Risk

No outstanding findings. The existing question and pull readers drive notifications, not a second poller. A recording backend returned `offline` twice without blocking the next event. Headless CLI tests passed without window dependencies. macOS delivery is outside scope and remains unsupported.
