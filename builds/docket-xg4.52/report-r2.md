## Summary
- The all-projects footer now uses the short capacity wording ("7 running", "Limit: 10", 8 px gaps) from 860 px until the full row fits. The tooltip still reads "Limit for all projects: 10". Below 860 px and from 1028 px up (1198 included) nothing changes.
- **The range is 860-1027 px, not the 860-914 px in the owner's question.** The design round only measured the Limit button's right edge. The full wording also pushes the repo share ("docket: 2 of 3") out of the footer from 944 px to about 1017 px (at 960 px the share ends at 1010 and the footer at 953). The picked short wording fixes that too, so it now runs until the full row fits with its right padding intact (1028 px). The coordinator approved this wider range.
- Code: `view.rs` (a `ALL_PROJECTS_FULL_FOOTER_WIDTH` constant and the `footer` all-projects branch now builds the row with a `FooterFit`, replacing the `finish_footer` call) and `builds.rs` (the 8 px gap, one `.gap(...)` branch). These are shared footer lines docket-xg4.51 may also touch.

## Evidence
- New render tests in `input_tests/footer_scope.rs`:
  - `all_projects_footer_controls_stay_inside_the_footer_from_600_to_1198`: 20 px steps plus every 1 px from 840 to 1040. The running status, Limit button and repo share must sit inside the footer and not overlap.
  - `all_projects_footer_uses_short_limit_wording_from_860_until_the_full_row_fits`: wording at 858, 860, 900, 914, 960, 1027, 1028 and 1198, the tooltip with the full wording, and the 8 px gap.
- Both pass. The final gate passed: `closeout.py gate docket-xg4.52 --gate 'nice -n 19 env CARGO_BUILD_JOBS=3 RUST_TEST_THREADS=3 scripts/gate.sh'` printed `gates fix/docket-xg4.52-short-limit: ok` at HEAD 14a45d891898e2a4596d2c023da07e0128fab474. It was the first gate failure (fmt only) that I then fixed in `14a45d89`.
- Pictures (made-up data, the offscreen window renderer, footer crops at 2x): `~/dev/utils/docket/builds/docket-xg4.52/evidence/manifest.json`, pairs under `evidence/pics/` for width-860-dark, width-900-dark, width-914-light, width-960-dark (new: the share clipped before, fits after) and width-1198-dark (identical). I looked at the 860 and 960 pairs. "Before" was captured by setting the constant to 0, which reproduces main. It was not a separate head.
- Captured: 2191c49974a0d1277c522e46c9466e48ee88a238 14a45d891898e2a4596d2c023da07e0128fab474
- Not a headless Sway: the pictures use the same offscreen renderer as the window tests.

## Merge Danger
Low. Layout only, in one footer branch. The step-down is a fixed width (content width 1014), not a measured row, so a very long repo name could still crowd the row. The repo share has a max width, and the sweep covers the fixture's names only. A measured step-down remains possible later. The hover gap is exact only in this range.

## Review notes
- Standards: followed the repo's footer-fit pattern (`FooterFit`, no new abstraction); named constant; no dead code. The throwaway capture test was not committed.
- Spec: the picked wording, gaps, tooltip, the 860 and 1198 boundaries, and the sweep covering the share as well as the Limit button. The range widening was approved by the coordinator.
- Risk: no persistence or wire formats. Open: the fixed-width rule above. Unverified: no live app run; no real Sway pictures. The extra "record gates" step is the same command as the final gate, so it was not run twice.
- Discovered work: none beyond the fixed-width caveat.
- No test sessions or other terminals are left running (gate terminals t7tz and t7v0 have exited).
