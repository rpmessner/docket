# docket-4bo.16 — recapture on the current base

Publish refused: the integration branch moved to `cd2a0e83ea0b2d0312e5ce76a422d8fb86b178e0` (pull request 276, scoped coordinators) after your captures at `0132f71`.

1. Merge `origin/feat/docket-dnc.37.3-split-desk` (at `cd2a0e8`) into `feat/docket-4bo.16-far-go`. Resolve nothing by hand without telling me; report conflicts.
2. Re-render the six studio pairs exactly as before (same fixture, widths, hover and capture paths), replacing the after files and, if the before base changed in a way that alters them, the before files. Update `evidence/manifest.json` only if names change.
3. Run `nice -n 19 env CARGO_BUILD_JOBS=3 RUST_TEST_THREADS=3 scripts/gate.sh`.
4. Report in `builds/docket-4bo.16/report-r4.md` with the new head SHA, whether any picture changed from your previous set (byte-compare), and the exact line `Captured: cd2a0e83ea0b2d0312e5ce76a422d8fb86b178e0 <your new head>`. Send `[docket-4bo.16 report] PATH`.

Same boundaries: commit, never push.
