# docket-pos — Lettered, refreshed integration base

## Summary

Merged `20811954` into `fix/docket-pos-pick-grid` at `4aed4146` without conflicts. No further product changes. The grid pairs lettered headings with one-line picks, keeps rounded dark thumbnails on hover and focus, and crops wide previews. Picking still records the full name.

## Evidence

Captured: 208119542c109f26312bb54967a7b2cca3d544a8 4aed4146777d5698393f85a318a64f1e6e045b20

Recaptured all eight whole-window `Request::Shot` PNGs listed in `builds/docket-pos/evidence/manifest.json` on the new base and merged tip: `docket-pos/658-dark-hover`, `docket-pos/658-light-rest`, `docket-pos/1198-dark-rest`, `docket-pos/1198-light-focus`. Same synthetic North Pier data. All eight match the design round's current and Lettered images outside the generated question ID (zero other RGB pixel differences).

`nice -n 19 env CARGO_BUILD_JOBS=3 RUST_TEST_THREADS=3 scripts/gate.sh` exited 0. Window: 660 passed, 0 failed, including all six grid tests. Cargo deny passed; text guard: 1105 tests, 0 expectations. Python: 10 and 29 tests, both OK. `docket check` valid, no errors. `git diff --check` passed; clean worktree.

## Review notes

Standards: same three-file change as round two, no capture hooks committed. Spec: two long names fit at 658 and 1198, with separate button bounds inside the card. Risk: linked-reader checks passed; no storage or wire changes. No open findings. Offscreen Linux verification only, not the installed Mac app. No terminals or windows started.

## Try it

Compare `658-dark-hover-before.png` and `658-dark-hover-after.png` in the evidence folder. The two overlapping labels become separate Pick A and Pick B buttons. Native GPUI; no browser preview or recording.
