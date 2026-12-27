## Summary

New look for buttons, dropdowns and tabs on every screen. `crates/docket-window/src/kit.rs` now draws raised keys, flat dropdowns, bordered form dropdowns, joined page tabs, outlined top-bar tabs, quiet icon tools, and flat results. List uses sunken choice tracks. Existing links, Hide tickets, action order, wording, and filled Approve stay as shown in A.

Tickets: docket-euh.1
Design: docket-euh.1 docket-q-db38132a1c6b5ce6 23f2586c30b0fb25dc01cf9144294e47cbe98b4db91c507c11c7835d2a0615d8 A: build as drawn
Visual change: docket-euh.1/list-1600: selected tab joins the page; Status and Sort by in sunken tracks with the choice raised
Visual change: docket-euh.1/graph-1600: flat epic picker with a caret, quiet zoom tools, raised Fit key
Visual change: docket-euh.1/backlog-1600: raised Approve and Keep in Backlog buttons
Visual change: docket-euh.1/review-1600: flat decision picker, raised question actions
Visual change: docket-euh.1/settings-1600: raised form actions
Visual change: docket-euh.1/results-1600: joined note tabs, raised split Accept, dashed unavailable Send back, flat Accepted
Visual change: docket-euh.1/list-800-dark: the same List, narrow and dark
Visual change: docket-euh.1/greyscale-1600: button, picker and tab still read apart in greyscale

## Try it

No browser preview, unit, URL, database, walkthrough JSON or video. This is a native build and the brief calls for private headless Sway, with no browser checks. Open the before and after pairs in `~/dev/utils/docket/builds/docket-euh.1/evidence/`. In the greyscale plate, look for the raised Approve edge, the bare caret on `1 of 1`, the joined tab and the plain Accepted result.

To replay against made-up data on this machine, run `python3 /var/tmp/docket-euh.1-controls/capture.py before,A`. The script seeds its own temporary Git tickets and Docket config and closes the private compositor when it exits. The replay passed and saved the native frames in `/var/tmp/docket-euh.1-controls/raw/`. No scratch window remains.

Herdr terminals used and exited: `t9rs`, `t9rz`, `t9s2`, `t9s6`, `t9s8`, `t9sd`, `t9sg`, `t9sh`, `t9sq`, `t9sx`, `t9sy`, `t9t1`, `t9t3`, `t9t4`, `t9t7`, `t9t9`, `t9tb`, `t9tc`. No child agent sessions.

## Evidence

`~/dev/utils/docket/builds/docket-euh.1/evidence/manifest.json` lists the 16 PNGs. The capture ran the base and head binaries in private headless Sway with the harbour fixture, the approved light and dark palettes, and native 1× pixels. The fixture pins the example question IDs and review time shown in the approved images. ImageMagick `compare -metric AE` found zero differing pixels at native PNG depth in each pair, against the published before and the picked A at `dc16632ae7a77f4e1dfe639c42edf2391f81c9f9`.

| Change | After pixels different from A |
| --- | ---: |
| list-1600 | 0 |
| graph-1600 | 0 |
| backlog-1600 | 0 |
| review-1600 | 0 |
| settings-1600 | 0 |
| results-1600 | 0 |
| list-800-dark | 0 |
| greyscale-1600 | 0 |

- **Red then green.** `cargo test -p docket-window --locked buttons_have_a_three_pixel_bottom_edge_without_growing` first found a 1px key edge where 3px was expected. The `kit::tests` run then found the old boxed dropdown, icon, unselected tab and unselected choice, and the tinted result. Both runs exited 101 against the old faces and passed after the changes. Logs: `/var/tmp/docket-euh.1-controls-red.log`, `/var/tmp/docket-euh.1-controls-shapes-red.log`, and `/var/tmp/docket-euh.1-controls-shapes-green.log`.
- **Geometry and input.** The kit sheet tests check hover, press and keyboard focus against neighboring bounds and exercise Enter and Space. A separate native Backlog probe kept every changed pixel inside the Approve key both on hover and press. The native comparison opened a question, accepted a fixture result, and opened settings save preview. The press probe was kept out of the comparison run because releasing it does approve the fixture ticket.
- **Contrast.** The palette test covers default dark and light plus two low-contrast inputs, including the key fills, toolbar dropdown fills, and key, field and selected-tab edges. Native Backlog samples across the default, light and low-contrast source palettes measured button text at 6.02:1 or higher and the sampled bottom edges and selected tab outlines at 3.22:1 or higher. The existing model picker keeps its form border; no field was added to the approved screenshots.
- **Docket.** `docket check` in the main checkout returned valid with zero errors and existing warnings.

Captured: 5147a8d6492cb21d91028c12e933b669b0d3845c c2a958f7296e20c1e2a32d8172198e01c540701f

## Merge Danger

**Door:** two-way

**Blast Radius:** wide

Every screen's buttons, dropdowns and tabs change look; positions, focus paths and actions are unchanged and tested. Branches that draw their own controls (docket-n0r.7, n0r.8, n0r.9, n0r.10, n0r.16) will need a merge round and may need recaptures.

🤖 Generated with [Claude Code](https://claude.com/claude-code)
