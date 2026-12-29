# Range label mockups: docket-xg4.45

## What changed

Captured the native Change list with a made-up 10-change pull request in private headless Sway. The mockups use the existing list, row, and footer rendering. Only the range numbers differ within each set. `before.png` shows today's count and is shared context, not a third option.

- **Any of its content shows.** Count a row once any part of its card is visible, excluding the gutter.
- **At least half of it shows.** Count a row once at least half of its card is visible, excluding the gutter.

**Recommendation: Any of its content shows.** Both options remove the gutter-only row 7 at the end. Partway through, the half-card rule omits row 4 even though part of its preview is on screen.

## Evidence

Design pack: `builds/docket-xg4.45/evidence/design-pack.md`. Capture folder: `~/dev/utils/docket-xg4.45-range-label/.pi/design/docket-xg4.45/`.

| Change | Visible rows | Today (`before`) | Any of its content shows (`any-content`) | At least half of it shows (`half-content`) |
| --- | --- | --- | --- | --- |
| End, 658 px light | 8–10 | Showing 7–10 of 10 | Showing 8–10 of 10 | Showing 8–10 of 10 |
| Partway, 658 px light | 4–7, with 4 and 7 clipped | Showing 4–7 of 10 | Showing 4–7 of 10 | Showing 5–7 of 10 |
| End, 1198 px dark | 8–10 | Showing 7–10 of 10 | Showing 8–10 of 10 | Showing 8–10 of 10 |
| Partway, 1198 px dark | 4–7, with 4 and 7 clipped | Showing 4–7 of 10 | Showing 4–7 of 10 | Showing 5–7 of 10 |

Pinned evidence, in option and change order:

Image: https://github.com/rpmessner/docket/blob/76fe9e61ec1beb2a37b789657c64bf0fac1515e9/docket-xg4.45/end-658-light/before.png?raw=true
Image: https://github.com/rpmessner/docket/blob/76fe9e61ec1beb2a37b789657c64bf0fac1515e9/docket-xg4.45/end-658-light/any-content.png?raw=true
Image: https://github.com/rpmessner/docket/blob/76fe9e61ec1beb2a37b789657c64bf0fac1515e9/docket-xg4.45/middle-658-light/before.png?raw=true
Image: https://github.com/rpmessner/docket/blob/76fe9e61ec1beb2a37b789657c64bf0fac1515e9/docket-xg4.45/middle-658-light/any-content.png?raw=true
Image: https://github.com/rpmessner/docket/blob/76fe9e61ec1beb2a37b789657c64bf0fac1515e9/docket-xg4.45/end-1198-dark/before.png?raw=true
Image: https://github.com/rpmessner/docket/blob/76fe9e61ec1beb2a37b789657c64bf0fac1515e9/docket-xg4.45/end-1198-dark/any-content.png?raw=true
Image: https://github.com/rpmessner/docket/blob/76fe9e61ec1beb2a37b789657c64bf0fac1515e9/docket-xg4.45/middle-1198-dark/before.png?raw=true
Image: https://github.com/rpmessner/docket/blob/76fe9e61ec1beb2a37b789657c64bf0fac1515e9/docket-xg4.45/middle-1198-dark/any-content.png?raw=true
Image: https://github.com/rpmessner/docket/blob/76fe9e61ec1beb2a37b789657c64bf0fac1515e9/docket-xg4.45/end-658-light/half-content.png?raw=true
Image: https://github.com/rpmessner/docket/blob/76fe9e61ec1beb2a37b789657c64bf0fac1515e9/docket-xg4.45/middle-658-light/half-content.png?raw=true
Image: https://github.com/rpmessner/docket/blob/76fe9e61ec1beb2a37b789657c64bf0fac1515e9/docket-xg4.45/end-1198-dark/half-content.png?raw=true
Image: https://github.com/rpmessner/docket/blob/76fe9e61ec1beb2a37b789657c64bf0fac1515e9/docket-xg4.45/middle-1198-dark/half-content.png?raw=true

## Verification and review

- `nice -n 19 env CARGO_BUILD_JOBS=3 /usr/sbin/mise exec -- cargo build -p docket-cli --locked --offline` exited 0 in `t668`.
- `nice -n 19 python3 scripts/capture-range-prototype.py` exited 0 and captured all 12 PNGs. GPUI measured eight pixels of row 7's gutter in both end views, with no card content. Row 4 starts one pixel past its halfway point in both partway views.
- Tesseract read the expected label in all 12 PNGs. ImageMagick found identical pixels outside the label area in each set. All 12 local files match their pinned Git blobs byte for byte. No scratch Sway or Docket capture process remains.
- **Standards:** No Critical or Important findings against `29730edbf4c0191cd17c404208c147a63857b16d`. The marked fixture reuses the native list and starts only with explicit scratch settings. The fixture assumes the current row gutter is 16 px; discard its geometry rather than adopting it as a product implementation.
- **Spec:** No Critical or Important findings. Both options exclude a gutter-only row. The partway captures distinguish the thresholds using the same viewport, rows, and wording in each set. No product interaction or regression suite ran, per the mockups-only brief.
- **Risk:** Not applicable. The throwaway fixture does not change persistence, wire formats, public APIs, shared config, or concurrency.

## Commit and gate

Prototype HEAD: `ba8585da3ff3830298ed790a7fd0fe43888c8a28`. The brief specifies no product gate for this design round, so no `closeout.py gate` was run. `/usr/sbin/mise exec -- cargo fmt --all --check` and `git diff --check 29730edbf4c0191cd17c404208c147a63857b16d...HEAD` passed at that HEAD. `docket check` in the main checkout returned valid with existing ticket warnings.

Remaining: owner picks a threshold. Implement and regression-test the chosen rule in a separate build.
