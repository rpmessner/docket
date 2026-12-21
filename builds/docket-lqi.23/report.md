# docket-lqi.23 — full Mac run passed

[Hosted run 49595075309](https://github.com/rpmessner/docket/actions/runs/49595075309) passed on `cf872e41a258f8120f36adebb6b537d4a9a8cd42` in 11m41s. I checked the head, conclusion and log: all eight previously failing tests passed, `test tests::note_dates_match_local_date ... ok`, and the window suite reported 436 passed, 0 failed, 0 ignored. No second run needed. The Linux gate passed on the same clean head.

## Causes and fixes

M3/M4 require a private runtime even for an explicit override. `tempfile` directories and ordinary `create_dir` request 0777 before umask (0755 under the Linux probe's 0022). A temporary Linux probe invoked the actual `control/darwin.rs` runtime check inside both CLI fixtures. Both failed with the hosted 0700 error before the change and passed after it. Removed the probe; retained the hosted tests and platform policy tests.

- `summary_prints_actions_once_and_reads_older_log_records`: created both the runtime root and pre-existing `docket` child with mode 0700. The mock listener and summary assertions are unchanged.
- `window_commands_need_a_live_window`: created a 0700 runtime root so discovery can create its own private child and reach the expected no-window error.

Headless sessions use explicit content sizes, not native title bars. Linux registered Geist; AppleTextSystem used `.SystemUIFont`. Switching just the UI face to DejaVu Sans on Linux reproduced the four layout failures below. The measurements are from Linux, not estimates of Apple glyph widths. Input sessions now register bundled Geist per app before first draw and report measured bounds on failure. Native font selection is unchanged.

- `finished_epic_views`: at 1198 the wider tabs pushed Work approvals behind the right arrow. Questions measured 86 vs 84 px; Work approvals fit at x=1055, width 115 with Geist.
- `inline_machine`: at 658 with three machines the wider layout scrolled beta out (right 678 vs scroller right 576); Geist fit both at right 577 on the original base. The integrated picker threshold test also passed.
- `narrow_project_badges`: at 520 the wider overflow button measured 124 vs 119 px and all three projects collapsed into +3 instead of project-05 plus +2.
- `wake::steps::decision_strip`: the isolated child succeeded in opening Answered but hid 11 pending instead of 8 at the 300 px split. Forcing the wider face inside the child's cleared environment reproduced the exact mismatch. The child uses the same pinned session setup.
- `paired_pull_changes`: the chart stub relied on `/usr/bin/dd ... status=none`. Making dd unavailable reproduced a missing viewer rather than the second URL. Stream the selected PNG with `/bin/cat`, as the adjacent fixture does, and assert the first chart opened before advancing.
- `paired_preference_survives_single_fallback`: the same failed chart stream prevented the fallback message. The same portable stub and first-chart check now precede the original fallback and preference assertions.

## Review

Reviewed against `b6527d180fd1ad76ffb6688e7f2aba1f57caf905`, separating the coordinator-requested integration update through `508aa15` (#214 and #215) from the six files changed for this ticket.

- Standards: fixed the initial Clippy `items_after_statements` failure in `help.rs` by moving the import. No open findings or lint exceptions.
- Spec: no missing checks or weakened assertions. The hosted CLI reached the local-date test. No workflow, platform policy or native layout change for this ticket. No open findings.
- Risk: the font override is test-only and app-local, not a process-wide environment change. Parallel Linux and hosted window suites passed, including the isolated child. No persistence, wire, public API or shared configuration changes. No open findings.

## Verification and handoff

Commits: `894b81a` private fixtures, `814dd4a` chart stub, `28942df` input font and diagnostics, `7487e73` import placement, `cf872e4` integration sync. `docket check` valid with no errors; unrelated claimed-ticket warnings. No scratch terminals. No remaining build work.

Final `CARGO_BUILD_JOBS=4 RUST_TEST_THREADS=4 nice -n 19 scripts/gate.sh` exited 0. Linux log: `/tmp/docket-lqi23-final.log`.

```text
test tests::note_dates_match_local_date ... ok
test result: ok. 436 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 37.95s
advisories ok, bans ok, licenses ok, sources ok
lint floor ok (68 entries, 6 crates)
crates/docket-platform/tests/boundary.rs: OK
test tests::platform_names_stay_in_platform ... ok
text guard ok (786 tests, 0 expectations)
Ran 10 tests in 0.234s
OK
```

## Not verified

No live native window or owner's Mac was used. The original failed log did not expose dd stderr or actual Apple font metrics, so the precise dd failure and native glyph widths were not directly measured. The controlled Linux reproductions and full hosted rerun verify the fixture changes, not native visual parity.
