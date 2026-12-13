# docket-dnc.24 — triage R2

Fetched and merged `origin/main` at `0446b655efd5744071725b87414f255846765d3d` into `feat/docket-dnc.24-timeline-triage`. Clean worktree; no publication.

- `cdc9e7b3c85a5cf6ff67d252116389e2e90533eb` — merge, resolving `input_tests/wake.rs`, `timeline.rs` and `timeline/view.rs`. Timeline derives status from live state when rendering, keeps deferred/closed styling, and shows **claimed, nothing running** for a stale claim. The CLI triage queue uses the same live-aware readiness as ages.
- `7a617a5c6912c7c6eac739f0aab2f3dfba132c4d` — Close as stale checks a fresh Herdr snapshot using `graph::building`. Reachable with no matching build permits a stale claim to close. A live label refuses closure. Offline `in_progress` refuses with an explicit Herdr-unavailable reason.
- `1a2441b7945fe8464dbe13e7b7b088f5e88b1061` — dedicated triage cell and updated pointer tests.

**The right-hand cell reads better.** The old controls covered precisely the dates the owner needs to decide. At 880 logical px or wider the fixed right column leaves Idle / Age to its left and keeps markers aligned on hover. Below 880 the title and bar stay on top, with Idle / Age under the title and controls on the right beneath the bar. The extra row height trades some density for legibility; no wrapping or marker overlap at 520 px. Controls, confirmation and receipts share the cell. If integrating split-desk, feed the Timeline its actual pane width in `timeline/view.rs`.

Captures in `builds/docket-dnc.24/evidence/`: `triage-r2-{initial,buttons,confirming,refusal,still-wanted,defer,close-stale,narrow,stale,workspace}.png`. Compared against R1. GPUI test windows exercised the actions; `workspace` is a selected ticket with a fresh note and visible diamond in the rebuilt desktop window. Silent workspace 15, PID 3103911, isolated `/tmp/triage-r2-ui.xJXTvx/{run,state,config}`, scratch repo only, no coordinator. Closed after verifying runtime; final client check found only a different, normal-runtime window.

## Verification

- `cargo test -p docket-window input_tests::wake`: 9 passed, including both `stale_claim_go` and new `triage_stale_claim` (two rendered clicks, reason stale, exactly one notice), live and offline refusals, Undo and keyboard tests.
- `cargo test -p docket-window timeline::`: 3 passed. `cargo test -p docket-cli --test write triage`: 3 passed.
- `git diff origin/main...HEAD --check` clean; `docket check` valid. `scripts/gate.sh` exit 0 (t8q, `/tmp/docket-triage-r2-gate.log`); 119 window tests passed.

```text
advisories ok, bans ok, licenses ok, sources ok
lint floor ok (68 entries, 6 crates)
crates/docket-platform/tests/boundary.rs: OK
test tests::platform_names_stay_in_platform ... ok
text guard ok (243 tests, 0 expectations)
Ran 10 tests in 0.275s
OK
```
