# docket-hlp — picture tests no longer compete across headless executors

Branch `fix/docket-hlp-gate-flake`, clean, two commits over integration `289473d5d06b29f04be24cf1aa9b6b5695aa513b`:
- `dbfa4198d83d5b60e2f292ff068ee413a3bee549` isolate permits and add a saturation regression.
- `2fdd8a74407641326ce2374970c761e8adc9e93f` keep the production pool compiled and tested, scope the override to test loaders.

## Cause and fix

All 19 failures below share one cause. Design and pull pictures competed for six process-wide permits. An app can run until parked while its loader waits on a different test's executor. Releasing a permit wakes the waiter but cannot pump the parked app before its assertion. No child timeout was involved: `input_tests/wake.rs` waits for output.

In `crates/docket-window/src/pulls/images/queue.rs` test loaders now share six permits per test thread. A permit retains its originating pool even if a background job releases it. Production still uses the same static six-slot pool: a single window needs a combined bound across cards and pulls, not specifically a process-wide policy. There's no need to change it for this bug. No gate, product behavior, cache policy, timeouts or existing assertions changed.

The regression holds six slots, checks the seventh waits, checks another thread gets a slot immediately, and checks release unblocks the seventh. It failed on the shared pool (`queue.rs:215`, other poll not ready), then passed. The priority/cancellation test now exercises the real static pool.

## Measurements

Logs relative to `/home/rpmessner/dev/utils/docket-gateflake/.pi/`. `load.py` runs nice 19 window lib tests with a competing nice 19 workspace test in `.pi/competition` at two jobs/threads. `window-N.log` is the full output per run; `load-*.log` records competition, stopped when measuring ended.

- Before: `before/`, cd661b0, 7 complete two-thread runs, 557 passed each, zero failures. An eighth was interrupted by the outer command limit and not counted. Synced 289473d after the other merges. Coordinator redirected reproduction to inbox 86d6ca7: `inbox-red.log`, 10/10 design tests failed at three threads. `inbox-loaded/window-1.log`, cold target, three jobs/threads under load, **1/1 run failed, 19 distinct failures** (stop criterion). Read-only detached checkout removed. `inbox-before/` was an argument error, not a test run.
- Independent publish evidence: `builds/docket-hlp/publish-4kb24-failed-gate-3threads.log` contains 12 failures (550 passed); all are in the list below. Its missing-target site is `input_tests.rs:117` instead of 118. The three earlier unpublished logs cannot be attributed by name.
- Final branch: `final-full/`, **20 consecutive loaded runs at 2/2, 562 passed each, zero failures**. `final-2/`, `final-3/`, `final-4/`: **20/20 loaded runs green at each thread count**, all 19 picture tests plus both queue tests (1,260 passes). No failed tests in competing logs. These repeat the earlier green `full-after/` and `matrix-{2,3,4}/` after the Clippy correction. No test terminals started; no load left running.

### Failure inventory (86d6ca7)

Under `input_tests::design::` (`input_tests.rs:118` unless specified):
- `design_card_at_both_widths` — `input_tests/design.rs:397`, unwrap None.
- `dock_design_without_pairs` — missing viewer dock.
- `failed_option_has_no_pick_until_retry` — missing Image unavailable.
- `grid::forecast_grid` — `input_tests/design/grid.rs:132`, Pick Line not visible.
- `grid::forecast_legacy` — missing Wind/Bars-after.png.
- `grid::grid_columns` — `input_tests/design/grid.rs:71`, Pick Area not visible.
- `grid::narrow_grid_keeps_before_beside_each_option` — missing Wind/Line-before.png.
- `paired_design_changes_follow_the_selected_option` — missing Paired.
- `switching_options_keeps_after_despite_identical_before_images` — missing Trend/peaks-after.png.
- `switching_options_keeps_the_change_or_falls_back_if_the_side_is_unavailable` — missing Next.

Under `input_tests::pane_pulls::screenshots::` (line numbers in `input_tests/pane_pulls/screenshots.rs` unless specified):
- `menu_screenshot_retry_uses_the_same_slideshow` — `input_tests.rs:118`, missing Retry screenshot.
- `paired_preference_survives_single_fallback` — :134, open chart None instead of asset 123.
- `paired_pull_changes` — :73, same open chart mismatch.
- `resting_screenshots` — :178, file not found on unwrap.
- `resting_screenshots_retry_without_opening_reader` — `input_tests.rs:118`, missing Retry screenshot.
- `resting_screenshots_skip_unavailable_image` — :204, None instead of after.png.

Other:
- `input_tests::pull_card_renders_screenshot_pair_and_opens_viewer` — `input_tests.rs:118`, missing original.
- `input_tests::pull_failed_image_keeps_link_and_one_click_approval` — `input_tests.rs:118`, missing failed image.
- `questions::design::tests::reopening_a_question_reuses_decoded_images_without_disk_or_gh` — `questions/design/tests.rs:241`, Blue and Red not both pickable.

## Standards

Reviewed against a5f7de3d12923a8e0ec0ad565f48a89f28c9bf8f, separating the three integration PRs from the one-file ticket diff. Fixed the initial gate's `cfg_not_test` denial (`gate.log`) and local import placement warning. No lint exceptions or open findings.

## Spec

No open findings. Same assertions and concurrency bound, no retries, sleeps or gate edits. Reproduction used the coordinator-specified inbox revision; proof used the integration branch with the fix.

## Risk

No open findings. Permit ownership crosses threads without looking up a second pool on drop. Production priority and cancellation remain covered. Isolation assumes headless tests pump on their test threads; separate apps deliberately run on one thread would still share capacity. No persistence, wire or public API changes.

## Final gate

After fetching and merging `origin/feat/docket-dnc.37.3-split-desk` (already current), `CARGO_BUILD_JOBS=2 RUST_TEST_THREADS=2 nice -n 19 scripts/gate.sh` exited 0. Full output: `.pi/final-gate.log`. Rust result lines sum to 932 passed, 0 failed; CLI fixture printed missing evidence/recommendation warnings. `docket check` valid, unrelated ticket warnings. `git diff --check` clean.

```text
test result: ok. 562 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 134.95s
advisories ok, bans ok, licenses ok, sources ok
lint floor ok (68 entries, 6 crates)
text guard ok (940 tests, 0 expectations)
Ran 10 tests in 0.243s
OK
```

Remaining: coordinator publication and ticket close-out. Keeping failed publish logs in the dispatch skill is separate skills-repo work.
