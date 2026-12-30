# Home recapture after merging main

Captured: 22a8f94699955e7e2b6e656d145fe9932444d2e9 b3e6fd661f22813ae79dadbdb118eb82d0974b64

Main merged without conflicts. Home's flat buttons and keyboard-scrollable pane now use the shared control kit. The move keeps their styling and key bindings. Nothing was pushed. A fresh fetch before writing confirmed that the captured base was still the tip of `origin/main`.

## Picture differences from round 3

The [manifest](evidence/r4/manifest.json) and PNG names are unchanged. Both binaries came from `cargo build --locked -p docket-cli` in the normal dev profile. The private headless Sway runs checked each window's source SHA and size. Both sides used identical copies of the same invented projects, the same theme and the same isolated Herdr and forge endpoints.

| Pair | Board picture | Home picture |
| --- | --- | --- |
| Lane order | Seven Building spinners at different rotation frames | Pixel-identical |
| Card detail | One Building spinner at a different rotation frame | Pixel-identical |
| Start order | Same busy Board picture as lane order | Pixel-identical |
| Blocked causes | Same busy Board picture as lane order | Pixel-identical |
| Responsive lanes | Seven Building spinners at different rotation frames at 1130×900 | Pixel-identical |
| Empty lanes | Two Building spinners at different rotation frames | Pixel-identical |
| Read states | Nine Building spinners at different rotation frames | Pixel-identical |

The [pixel comparison](evidence/r4/pixel-comparison.txt) also covers the eight supplemental pairs. All supplemental Home pictures and the no-tickets Board picture are pixel-identical. The seven other supplemental Board pictures differ only in their Building spinners. These spinners use the existing `building_turn()` animation. Neither main's merged controls nor the kit move changed the captured layout or text.

## Verification

`nice -n 19 env CARGO_BUILD_JOBS=3 RUST_TEST_THREADS=3 scripts/gate.sh` exited 0, including Home's keyboard disclosure test. One macOS-only script test skipped on Linux. See the [gate log](evidence/r4/gate.log) and [capture log](evidence/r4/capture.log). `docket check` found no record errors. No private Sway window or process remains. The built-in offscreen `docket ui shot` was not retested; these are native window captures.

To try the merged build, run `docket ui send home`, then use Tab and Enter on a `Show N more` link. The lane expands without highlighting a ticket-view tab. Run `docket ui send board` to return to Board and restore its highlight.
