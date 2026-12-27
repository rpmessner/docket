# docket-euh.1 — controls design round

**A: as specified.** Throwaway prototype `3e82dcbf04d5110dff324726e31876dc3ef12faa`, based on `5147a8d6492cb21d91028c12e933b669b0d3845c`. Pictures only; do not merge the prototype.

Design pack: `~/dev/utils/docket/builds/docket-euh.1/evidence/design-pack.md`.

## Changes in evidence order

1. `list-1600`: joined List tab and recessed Status and Sort by tracks with raised selections. Clear filters is a small key.
2. `graph-1600`: joined Graph tab, flat epic picker, quiet zoom tools and a raised Fit key. Epic map is unchanged.
3. `backlog-1600`: raised Approve and Keep in Backlog buttons. Button count, emphasis and Hide tickets are unchanged.
4. `review-1600`: flat queue picker, raised question actions. History and the evidence link are unchanged.
5. `settings-1600`: raised form actions. The crops show Discard and Preview and save, then Keep editing and Save. The radio rows stay as they are.
6. `results-1600`: joined existing note tabs, raised split Accept, dashed unavailable Send back, and a flat Accepted receipt after approval.
7. `list-800-dark`: same List with narrow Tickets/Decisions tabs and outlined top-bar selection.
8. `greyscale-1600`: details from all six light screens. The raised bottom, down caret and page-connected outline survive in greyscale. Graph’s `1 of 1` has only the caret to advertise the picker; it is the one to watch for discoverability.

No screen-specific design choice needs a decision beyond A. There is no existing in-form value dropdown in these six scenes. The approved Every control sheet remains the reference for that border; no example field was added to a real page.

## Evidence and checks

- Built the base archive and the throwaway prototype with `nice -n 19 env CARGO_BUILD_JOBS=3 CARGO_TARGET_DIR=/var/tmp/docket-euh.1-controls-design/target /usr/sbin/mise exec -- cargo build --locked --offline -p docket-cli`. The final prototype build also set `CARGO_BUILD_WARNINGS=deny`; exit 0, no warnings.
- `python3 /var/tmp/docket-euh.1-controls-design/capture.py before,A`: exit 0. Native GPUI on private headless Sway. The script checked the screen text in both versions, opened the results, accepted a fixture result, and previewed a fixture settings edit. Both 800-dark frames loaded List. No real records or windows were used.
- `python3 /var/tmp/docket-euh.1-controls-design/contrast.py`: exit 0. Sampled real Backlog pixels in light, default and low-contrast-source palettes. Button text: ≥6.02:1; bottom edges and selected tab outline: ≥3.22:1. These are spot checks, not bounds for every control state.
- In a separate scratch run, the Approve button changed on hover and press; all pixels outside its masked rectangle matched. Tab showed a visible focus ring on List’s Blocked choice. No claim of full keyboard or geometry coverage.
- `cargo fmt --all --check`, `git diff 5147a8d6492cb21d91028c12e933b669b0d3845c...HEAD --check`, and main-checkout `docket check` passed. Docket reported zero errors and existing warnings on unrelated tickets. No product test suite or closeout gate for this mockup round, per t805.
- All private Sway/window PIDs exited; no scratch windows were left in Hyprland. Capture terminal addresses: `t9pq`, `t9pr`, `t9pt`, `t9py`, `t9pz`, `t9q0`, `t9q2`, `t9q3`, `t9q5`, `t9q6`, `t9q7`, `t9q8`, `t9q9`, `t9qb`, `t9qc`, `t9qf`, `t9qg`, `t9qh`, `t9qj`, `t9qp`, `t9qq`, `t9qx`, `t9qy`, `t9qz`, `t9r4`. Early capture probes hit fixture/OCR or click-target issues; the final paired run passed.

## Review notes

- **Standards:** reviewed against the pinned base. No Critical or Important findings remain. Fixed a selected top-bar tab change that truncated the example project name early by keeping its baseline layout box and drawing the outline inside it.
- **Spec:** no Critical or Important findings for the mockup. Confirmed the existing actions, labels, links, fold, split Accept and tab locations. No broader rollout or exhaustive control-state check was attempted; those belong to the product build.
- **Risk:** not triggered. The prototype changes presentation only, with no persistence, wire format, public API, configuration or concurrency changes.

## Picture folder

`~/dev/utils/docket-worktrees/docket-euh.1-controls-design/.pi/design/docket-euh.1/`

Option A maps to all eight changes listed above. Each uses its own before file followed by its A file. Asset commit: `dc16632ae7a77f4e1dfe639c42edf2391f81c9f9`.

Image: https://github.com/rpmessner/docket/blob/dc16632ae7a77f4e1dfe639c42edf2391f81c9f9/docket-euh.1/list-1600/before-list-1600.png?raw=true
Image: https://github.com/rpmessner/docket/blob/dc16632ae7a77f4e1dfe639c42edf2391f81c9f9/docket-euh.1/list-1600/A-list-1600.png?raw=true
Image: https://github.com/rpmessner/docket/blob/dc16632ae7a77f4e1dfe639c42edf2391f81c9f9/docket-euh.1/graph-1600/before-graph-1600.png?raw=true
Image: https://github.com/rpmessner/docket/blob/dc16632ae7a77f4e1dfe639c42edf2391f81c9f9/docket-euh.1/graph-1600/A-graph-1600.png?raw=true
Image: https://github.com/rpmessner/docket/blob/dc16632ae7a77f4e1dfe639c42edf2391f81c9f9/docket-euh.1/backlog-1600/before-backlog-1600.png?raw=true
Image: https://github.com/rpmessner/docket/blob/dc16632ae7a77f4e1dfe639c42edf2391f81c9f9/docket-euh.1/backlog-1600/A-backlog-1600.png?raw=true
Image: https://github.com/rpmessner/docket/blob/dc16632ae7a77f4e1dfe639c42edf2391f81c9f9/docket-euh.1/review-1600/before-review-1600.png?raw=true
Image: https://github.com/rpmessner/docket/blob/dc16632ae7a77f4e1dfe639c42edf2391f81c9f9/docket-euh.1/review-1600/A-review-1600.png?raw=true
Image: https://github.com/rpmessner/docket/blob/dc16632ae7a77f4e1dfe639c42edf2391f81c9f9/docket-euh.1/settings-1600/before-settings-1600.png?raw=true
Image: https://github.com/rpmessner/docket/blob/dc16632ae7a77f4e1dfe639c42edf2391f81c9f9/docket-euh.1/settings-1600/A-settings-1600.png?raw=true
Image: https://github.com/rpmessner/docket/blob/dc16632ae7a77f4e1dfe639c42edf2391f81c9f9/docket-euh.1/results-1600/before-results-1600.png?raw=true
Image: https://github.com/rpmessner/docket/blob/dc16632ae7a77f4e1dfe639c42edf2391f81c9f9/docket-euh.1/results-1600/A-results-1600.png?raw=true
Image: https://github.com/rpmessner/docket/blob/dc16632ae7a77f4e1dfe639c42edf2391f81c9f9/docket-euh.1/list-800-dark/before-list-800-dark.png?raw=true
Image: https://github.com/rpmessner/docket/blob/dc16632ae7a77f4e1dfe639c42edf2391f81c9f9/docket-euh.1/list-800-dark/A-list-800-dark.png?raw=true
Image: https://github.com/rpmessner/docket/blob/dc16632ae7a77f4e1dfe639c42edf2391f81c9f9/docket-euh.1/greyscale-1600/before-greyscale-1600.png?raw=true
Image: https://github.com/rpmessner/docket/blob/dc16632ae7a77f4e1dfe639c42edf2391f81c9f9/docket-euh.1/greyscale-1600/A-greyscale-1600.png?raw=true
