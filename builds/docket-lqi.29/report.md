# Design pack: Retina details · docket-lqi.29

## UI

**Recommend Filled.** One continuous background connects each failure to its own View run link, even across a wide card. Plain keeps the same spacing but leaves the card background visible.

Folder: `~/dev/utils/docket-retina/.pi/design/docket-lqi.29/`

- `today` — current two failed checks, parenthesized Answered count, overlapping tooltip and low-contrast light zero tiles.
- `filled` — one rounded fill per check, including View run. The link keeps its underline and external-link icon.
- `plain` — no check background or separate link cell in either theme.
- Both proposals show the full 82 in a tab pill, put Hide decisions below the toggle and give zero counts a visible neutral tile. No copy or action changes.

`desk-1198-{dark,light}.png` shows all four findings together. `checks-658-{dark,light}.png` shows the narrow card and tabs. Each option has all four files.

## Data
Skipped: no table or column changes.

## State
Skipped: no state table or event changes.

## Flows
Skipped: Data and State skipped.

## Evidence

Whole-window `Request::Shot` captures of a fictional photo project using the system light and dark palettes. Offscreen GPUI at 2×, not native Mac screenshots. Shot creates a new window without a pointer, so the fixture replays today's tooltip at the icon center and shows the proposed tooltip at the existing keyboard-tip anchor. The Answered total is fixture data.

Published by coordinator; all 12 Git blobs match local PNGs. Published paths use scene/option.png.

Image: https://github.com/rpmessner/docket/blob/e0a00780d2f43fa8c89d5df31dab2ea6100f6c66/docket-lqi.29/desk-1198-dark/today.png?raw=true
Image: https://github.com/rpmessner/docket/blob/e0a00780d2f43fa8c89d5df31dab2ea6100f6c66/docket-lqi.29/desk-1198-dark/filled.png?raw=true
Image: https://github.com/rpmessner/docket/blob/e0a00780d2f43fa8c89d5df31dab2ea6100f6c66/docket-lqi.29/desk-1198-dark/plain.png?raw=true
Image: https://github.com/rpmessner/docket/blob/e0a00780d2f43fa8c89d5df31dab2ea6100f6c66/docket-lqi.29/desk-1198-light/today.png?raw=true
Image: https://github.com/rpmessner/docket/blob/e0a00780d2f43fa8c89d5df31dab2ea6100f6c66/docket-lqi.29/desk-1198-light/filled.png?raw=true
Image: https://github.com/rpmessner/docket/blob/e0a00780d2f43fa8c89d5df31dab2ea6100f6c66/docket-lqi.29/desk-1198-light/plain.png?raw=true
Image: https://github.com/rpmessner/docket/blob/e0a00780d2f43fa8c89d5df31dab2ea6100f6c66/docket-lqi.29/checks-658-dark/today.png?raw=true
Image: https://github.com/rpmessner/docket/blob/e0a00780d2f43fa8c89d5df31dab2ea6100f6c66/docket-lqi.29/checks-658-dark/filled.png?raw=true
Image: https://github.com/rpmessner/docket/blob/e0a00780d2f43fa8c89d5df31dab2ea6100f6c66/docket-lqi.29/checks-658-dark/plain.png?raw=true
Image: https://github.com/rpmessner/docket/blob/e0a00780d2f43fa8c89d5df31dab2ea6100f6c66/docket-lqi.29/checks-658-light/today.png?raw=true
Image: https://github.com/rpmessner/docket/blob/e0a00780d2f43fa8c89d5df31dab2ea6100f6c66/docket-lqi.29/checks-658-light/filled.png?raw=true
Image: https://github.com/rpmessner/docket/blob/e0a00780d2f43fa8c89d5df31dab2ea6100f6c66/docket-lqi.29/checks-658-light/plain.png?raw=true

## Review notes

- Standards: reviewed `22dd73b3...d2cfcec6`. Required board fixture fix `cd5e01e0`, disposable capture prototype `d2cfcec6`. No product commit to integrate. No open Critical or Important findings.
- Spec: all four findings visible in both wide themes, two failures in both widths. Composition: major grouping issue fixed by clearing both the link fill and the residual outline; major overlap fixed by anchoring below the toggle. Minor rhythm issues addressed by matching the tab pill and restoring light zero tiles. Balance passes. No new clipping observed.
- Risk: no persistence, protocol, public API, shared configuration or concurrency changes. The output-directory switch and simulated hover are mockup aids only. Discard this branch after review.
- Verification: `cargo test -p docket-window --lib --locked retina_views -- --nocapture` with RETINA set to each fresh absolute option folder: 1 passed, 0 failed per run. ImageMagick confirmed 6 × 2396×1640 and 6 × 1316×1640 PNGs. `cargo fmt -p docket-window --check` and `git diff --check` passed. Main checkout `docket check`: valid, no errors, unrelated claimed-ticket warnings. No child terminals or live windows. No product gate requested.

Remaining: owner choice on `docket-q-c42a609b1ad7bba2`. Live hover, 1× and native Mac verification belong to the implementation round.
