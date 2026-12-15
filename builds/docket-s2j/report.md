# docket-s2j — build limit flicker

Commit `86e63183240582c4f55b645efcd020facb47322f` on `fix/docket-s2j-build-limit-flicker`. Merge of `origin/feat/docket-dnc.37.3-split-desk` reported already up to date.

Two causes reproduced in offscreen GPUI input tests:

- Writes are synchronous, not optimistic. A background model read started before the click could replace the successfully saved value after the click. The old code failed `build_limit_click_survives_an_in_flight_reload` at “pre-click reload reverted the repo limit”. Both global and repo saves now set `last_write` on success so the existing install guard rejects stale reads and retries. No pending state exists.
- Listeners captured an absolute value at render time. Three + clicks in one frame saved 1 rather than 3 even with the reload fix. The listener now applies the adjustment to the current limit on each click. `build_limit_clicks_before_redraw_accumulate` verifies 3 then 2 after −, both rendered and on disk. The existing failure test now also checks that a failed write keeps the saved value visible alongside the error.

## Standards
Ready. Resolved a Clippy nested-option warning by distinguishing disabled actions from Clear. Existing Open/Closed machine and Save effect preserved. No open findings.

## Spec
Ready. Both regressions red then green, fresh reload accepted, failure and retry covered. Only `crates/docket-window/src/{builds,input_tests}.rs` changed. CLI and owner checks untouched. No open findings.

## Risk
Ready. Reviewed against `ea9ef12f677fba1a61ea8a9ca5c19265b242c379`. A racing read can incur a retry; the test verifies a later disk snapshot still installs. No storage or wire changes. Input tests use repo limits in temporary repos; the global control shares the adjustment and successful-write paths. No live owner settings touched. No open findings or deferred review decisions.

## Verification

`nice -n 19 env CARGO_BUILD_JOBS=4 RUST_TEST_THREADS=4 scripts/gate.sh` exited 0. Full log: `/tmp/docket-s2j-gate.log`. Window suite 314 passed, 0 failed. Final checks:

```text
advisories ok, bans ok, licenses ok, sources ok
lint floor ok (68 entries, 6 crates)
crates/docket-platform/tests/boundary.rs: OK
test tests::platform_names_stay_in_platform ... ok
text guard ok (530 tests, 0 expectations)
Ran 10 tests in 0.276s
OK
```

Main checkout `docket check`: valid, no errors; unrelated warning `docket-lqi.2: claimed, nothing running`. Ticket in progress. Pre-existing untracked ticket in the worktree untouched. No scratch terminals or desktop windows started. Coordinator owns publication, install and ticket close.

## Try it

After coordinator installation, open Builds. Note the starting limit, click + once and wait through a refresh. It should stay one higher. Click + three times quickly, then − once: expect two more than before the burst. Reopen Builds and check it persists. Restore the original value (Clear if originally unset). Repeat for the other scope if desired. Native GPUI, no browser preview, database, walkthrough or video.
