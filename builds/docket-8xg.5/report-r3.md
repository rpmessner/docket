# Remote Triage footer copy

Under **Waits for**, the footer now says **Check the east pier ramp · Paused**. The First card still says **Waits for Check the east pier ramp · Paused**. The rendered offline test failed on the repeated wording before the fix and now checks both lines.

Merged #675 and recaptured all four pairs and footer extras in private Sway, using normal `dev` builds and the same Harbor, Herdr and forge fixtures. Confirmed the copy in the [offline capture](evidence/build-after-offline.png), [read-only capture](evidence/build-after-read-only.png), and [partial read](evidence/extra/build-after-partial.png). The [manifest](evidence/manifest.json) lists the pairs. The private session is closed.

**Try it:** Open another machine’s Triage tab and select a First card with a paused blocker. The card uses the full sentence; the footer shows just the blocker name and its status. The same wording stays visible after disconnecting.

**Gate:** `nice -n 19 env CARGO_BUILD_JOBS=3 RUST_TEST_THREADS=3 scripts/gate.sh` passed on the captured head (547s), including the rendered regression. `docket check` found no errors and reported existing ticket warnings.

Captured: a0befca764428c2082591e0491d6fe0584148962 c8def8403c974558e5949555f65e74d406a120f4
