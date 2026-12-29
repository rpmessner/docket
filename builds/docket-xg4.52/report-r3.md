## Summary
- The all-projects footer uses the short capacity wording ("7 running", "Limit: 10", 8 px gaps) from 860 px until the full row fits, **860-1027 px**. That is wider than the 860-914 px in the question: on main the repo share ("docket: 2 of 3") also clips from about 944 px to 1017 px, which the design round's Limit-only sweep missed. The tooltip keeps "Limit for all projects: 10". Below 860 px and from 1028 px up nothing changes.
- This round: merged cached `origin/main` (it contains "Merge pull request #580") and recaptured all five pictures with the real `docket ui`. No other code changes.
- Shared footer lines touched (docket-xg4.51 builds in the same code): `view.rs` (`ALL_PROJECTS_FULL_FOOTER_WIDTH` and the all-projects branch of `footer`, which now calls `footer_row` and `frame_footer` directly instead of `finish_footer`) and one `.gap(...)` branch in `builds.rs`.

## Evidence
Captured: 817b4155200cfae0b94d04d05acab84165a58a85 62566b86d8f9b9a76c12e670fa6b27743caa955e

- Method: a private headless Sway (`WLR_BACKENDS=headless`, own XDG dirs) running the real `docket ui` against made-up data. The data is a repo `docket` with an epic and five tasks, a global limit of 10, a repo limit of 3, and a fake `hc` that lists a global coordinator, seven working builds and two ended ones. A private listening socket stands in for Herdr. Window sizes are 860, 900, 914, 960 and 1198 px wide (light theme at 914 px). Crops are the bottom 54 px footer strip at 1x.
- Before is a separate build of `817b4155` (a scratch worktree, its own target dir). After is this head. The script is `~/dev/utils/docket/builds/docket-xg4.52/evidence/capture.py`; full-window shots sit next to the crops as `*-full.png`.
- Manifest: `~/dev/utils/docket/builds/docket-xg4.52/evidence/manifest.json`. Crops are in `evidence/pics/<change>/before.png` and `after.png`.

| change | before | after |
|---|---|---|
| width-860-dark | coordinator title cut, Limit label runs off the window | short wording, fits |
| width-900-dark | Limit button cut at the window edge | short wording, fits |
| width-914-light | Limit button touches the edge, share missing | short wording, fits |
| width-960-dark | Limit fits but the share is cut at the window edge | short wording, share visible |
| width-1198-dark | full wording | identical (0 px differing) |

Gaps read as the picked mockup: 8 px between "7 running", the Limit button, the divider and the share.
- Tests: `all_projects_footer_controls_stay_inside_the_footer_from_600_to_1198` (20 px steps plus every 1 px from 840 to 1040, running status, Limit and share inside the footer, no overlap) and `all_projects_footer_uses_short_limit_wording_from_860_until_the_full_row_fits` (wording, tooltip, gap; 858, 860, 900, 914, 960, 1027, 1028, 1198). Both pass.
- Final gate, run once on the merged head: `closeout.py gate docket-xg4.52 --gate 'nice -n 19 env CARGO_BUILD_JOBS=3 RUST_TEST_THREADS=3 scripts/gate.sh'` printed `gates fix/docket-xg4.52-short-limit: ok`. It is the same command and head the brief asks to record, so I did not run it a second time.

## Merge Danger
Low: layout in one footer branch. The step-down is a fixed content width (1014 px), not a measured row, so a very long repo name could still crowd the row; the repo share has a max width and the sweep uses the fixture names only.

## Review notes
- Standards: reuses `FooterFit`/`ShortCapacity`; one named constant; no dead code. The capture script lives in the evidence folder, outside the repo.
- Spec: picked wording, tooltip, 8 px gaps, 860 and 1198 boundaries, no clipping across the sweep. The range is wider than the question, as the coordinator approved.
- Risk: no persistence or wire formats. Open: the fixed-width rule above. Unverified: pictures use made-up data and a fake `hc`, not a live Herdr.
- Cleanup: the scratch worktree is removed, headless Sway and window processes exited with each capture, no test terminals are left (gate terminals t7tz, t7v0, t7vb exited).
