# Remote controls: alignment fixes

Commit `ee613484` on `feat/docket-euh.6-remote-controls`. The pairing note now sits above the action row on both PR #41 and PR #42. A fixed-width Backlog action slot lines up priorities and keeps the buttons right-aligned, including on cached cards.

Captured: 6307c4ec76767c617582ca5edbb43e78435b4364 ee613484b8fbc416978237a6d0096700e5534801

All [six comparison pairs](evidence/manifest.json) were recaptured against current `origin/main` in private Sway at 1600 × 1000, using the same light theme, fictional project, and stubs. Start with [Pull requests](evidence/pulls-after.png), [Backlog](evidence/backlog-after.png), and [offline Backlog](evidence/offline-after.png). The scratch window is closed.

Both rendered regression tests failed on the old geometry and passed with the fixes. The full `nice -n 19 env CARGO_BUILD_JOBS=3 RUST_TEST_THREADS=3 scripts/gate.sh` passed, including all 1,282 window tests. `docket check` reported no errors. Nothing was pushed.

To try it, open another machine’s Pull requests and Backlog. The pairing note should be above either action, and priorities should stay in one column beside both Bring back labels. The [previous audit](report-r2.md) still applies; the independent greyscale check and owner’s normal-day trial are open.
