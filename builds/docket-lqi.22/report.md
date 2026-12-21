# docket-lqi.22 — Mac test fixtures

**One green hosted run, not three.** The coordinator relayed the owner's revised acceptance: batch Mac checks, no further reruns. Run [49459961811](https://github.com/rpmessner/docket/actions/runs/49459961811), attempt 1, at `28696d2cbda87f65a6f9e34d6b6a7f8e0bc385fc`: build and tests jobs succeeded. I checked the individual suite logs, not just the non-blocking workflow conclusion. Core 112, Platform 19 reported passes (includes the isolated idle child), CLI without window 143, Window 339. Zero failures. Idle 60.003 s, 2 wakes, 0 ns reported CPU, RSS 7344 → 7728 KiB.

## Diagnosis and changes

All failures were class (a), test assumptions. No product, workflow or protected configuration changes in this slice. No outstanding (b) or (c) failures.

- Baseline 49450523428 showed **17** Window failures, not 21. Four path mismatches (evidence routing, evidence in place, ask/link HTML, first-repo onboarding) now use physical fixture roots. Five image failures (three resting screenshots, pull card viewer, cache) used GNU dd; `/bin/cat` streams the same bytes. This also covers the newly integrated design fixtures. Five JSON listings (decision places, all-projects draft, tab scroll, repo switch, watched send-back) passed escaped newlines through shell `echo`; `printf '%s'` preserves JSON. Two selection tests now expect primary selection only on Linux and verify explicit copy on both. `coordinator_failures` needed `/bin/mv` outside the restricted PATH. The wake wrapper line was a child failure, not a separate failure.
- A symlinked TMPDIR on Linux reproduced six CLI document failures (Foreman config, inferred prefix, worktree, piped path, registry, round scan) and the later remote global-coverage failure. Physical checkout roots fixed all seven; focused rerun 18 documents and 7 remote passed. The invalid-byte filename case stays enabled on Linux; excluded on macOS because the hosted filesystem rejects setup with EILSEQ. No ignored tests.
- `idle_cost` actually failed on an unexpected native wake before sampling CPU. Report native wake count, CPU and RSS over the full minute. The deterministic filter test requires zero wakes for unrelated paths and one for a burst of matching edits. Lost: automated detection of idle CPU ≥1% and any stray native wake; inspect the printed metric for those. Stream errors still fail. No workflow edit needed.
- 49452524206 exposed missing `/bin/cp` in the question snapshot stub; `/bin/sleep` now really delays the timeout stub too. 49453906065 exposed Apple's old sandbox Python (no tomllib) and a flaky inactive-repo badge. Resolve the runner's Python before Commands.setUp restricts PATH; pump GPUI's virtual debounce clock while awaiting native delivery. 49455357272 exposed empty terminal output: drain the PTY before closing its last slave. 49457133729 exposed `script: illegal option -- c`: use BSD argv on macOS, retain util-linux flags on Linux. 49458571580 exposed one flaky onboarding::wide failure (also printed by its child): wait for the actual FSEvents wake, not just a single immediate poll. Linux retains immediate readiness and one badge tick.

## Review

- Standards: reviewed against `c9bbfff8e974c62c29e4dfab40e69f9b364e1384`, separating integration merges through `8dc1f5a` from this ticket. Fixed lint findings in the test waker. No open Critical or Important findings. `git diff --check` clean.
- Spec: assertions retained, Linux readiness preserved, no load threshold in idle measurement. One green run meets revised acceptance only; it does not establish three-run stability. No open implementation findings.
- Risk: no runtime persistence, wire, API, config or concurrency changes by this ticket. The test-only wake channel observes the same pinned future. The focused onboarding and badge tests passed on Linux and the hosted Mac. The Mac job remains non-blocking. No open Critical or Important findings.

## Timing risks / remaining work

`inactive_repo_badge_tracks_asks_and_answers_without_switching` and `wake::onboarding::{wide,narrow,first_repo_needs_the_same_request_at_click_time}` depend on native delivery within five seconds on Mac. Only the badge and wide failed intermittently. `mac_watch::tests::edits_during_read_rename_removal_and_recreation_rearm_each_source` still has one-second functional delivery deadlines. `unavailable_herdr_does_not_hold_creation` checks a two-second response against a three-second stub. The PTY contract bounds command completion and readable output at ten seconds each. These are functional timeouts, not CPU/RSS gates. No more reruns requested; required-job policy belongs to docket-lqi.20. No scratch terminals, previews or windows opened.

## Commits and Linux gate

Ticket commits: `4410bee`, `bc24e02`, `eeeee10`, `ff42a6b`, `e1e1ab4`, `db4ef3c`, `1769e9b`, `28696d2`. Integration merges: `a8bd1b8`, `845ab1a`, `a67fb81`, `94697f6`. Branch renamed by coordinator to `feat/docket-lqi.22-mac-tests-green`. Pre-existing untracked ticket left untouched. Main-checkout `docket check`: valid, no errors, unrelated tracker warnings.

`nice -n 19 env CARGO_BUILD_JOBS=4 RUST_TEST_THREADS=4 scripts/gate.sh` exited 0. Full local output: `target/gate9.log`; hosted log: `target/286-1.log` in docket-macgreen. Final gate excerpt:

```text
advisories ok, bans ok, licenses ok, sources ok
lint floor ok (68 entries, 6 crates)
crates/docket-platform/tests/boundary.rs: OK
test tests::platform_names_stay_in_platform ... ok
test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.10s
text guard ok (623 tests, 0 expectations)
..........
----------------------------------------------------------------------
Ran 10 tests in 0.440s

OK
```
