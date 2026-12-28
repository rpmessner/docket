# docket-euh.1: Shared controls

Commit: `c2a958f7296e20c1e2a32d8172198e01c540701f` on `feat/docket-euh.1-controls`.

`crates/docket-window/src/kit.rs` now draws raised keys, flat dropdowns, bordered form dropdowns, joined page tabs, outlined top-bar tabs, quiet icon tools, and flat results. List uses sunken choice tracks. Existing links, Hide tickets, action order, wording, and filled Approve stay as shown in A.

## Evidence

Captured: 5147a8d6492cb21d91028c12e933b669b0d3845c c2a958f7296e20c1e2a32d8172198e01c540701f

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

## Review notes

- **Standards.** No Critical or Important findings remain. Removed the PR-specific disabled face, gave dropdown callers explicit label and value arguments, and routed page tabs and the existing model picker through shared faces. Fixed strict Clippy findings before the gate. Input tests now distinguish the raised key's smaller measured interior from its unchanged outer slot.
- **Spec.** No unresolved deviation from A. The greyscale plates still distinguish the raised edge, flat caret, joined outline, recessed track and flat receipt. The Graph picker is the weakest affordance: the caret is the only click cue next to `1 of 1`. If it proves hard to find in use, try a faint rest fill in a later design round. Backlog's repeated filled Approve and unchanged Hide tickets are deliberate in this slice. No new copy or hierarchy issue in the pinned frames.
- **Risk.** No storage, wire format, public API, config or concurrency changes. The main regression risk is shifting an action or its focus path under a new face. The kit, Backlog, reader, step and pull action tests cover the measured slots and keyboard or pointer paths. The native replay provides running-app evidence for the pictured screens. Left to the coordinator: any merge-round verification against a newer integration base.

## Final gate

Ran from `~/dev/utils/docket` in Herdr terminal `t9tb`:

```sh
timeout 7500 python3 ~/.agents/skills/dispatch/scripts/closeout.py gate docket-euh.1 --gate-timeout 7200 --gate 'nice -n 19 env CARGO_BUILD_JOBS=3 RUST_TEST_THREADS=3 scripts/gate.sh'
```

Exit 0 on `c2a958f7296e20c1e2a32d8172198e01c540701f`. This is the sole gate command for all changed paths. Receipt: `~/dev/utils/docket/builds/docket-euh.1/gates.json`. Format, workspace Clippy, no-desktop build, workspace tests, cargo-deny, lint floor, text guard, script tests, and mac tests all completed. The receipt uses the local tracking ref `02e88714d4faddf3f32f05234f6a55849075099d`; the captures use the brief's pinned base above.

## Try it

No browser preview, unit, URL, database, walkthrough JSON or video. This is a native build and the brief calls for private headless Sway, with no browser checks. Open the before and after pairs in `~/dev/utils/docket/builds/docket-euh.1/evidence/`. In the greyscale plate, look for the raised Approve edge, the bare caret on `1 of 1`, the joined tab and the plain Accepted result.

To replay against made-up data on this machine, run `python3 /var/tmp/docket-euh.1-controls/capture.py before,A`. The script seeds its own temporary Git tickets and Docket config and closes the private compositor when it exits. The replay passed and saved the native frames in `/var/tmp/docket-euh.1-controls/raw/`. No scratch window remains.

Herdr terminals used and exited: `t9rs`, `t9rz`, `t9s2`, `t9s6`, `t9s8`, `t9sd`, `t9sg`, `t9sh`, `t9sq`, `t9sx`, `t9sy`, `t9t1`, `t9t3`, `t9t4`, `t9t7`, `t9t9`, `t9tb`, `t9tc`. No child agent sessions.
