# docket-4kb.13 · Pull request approval buttons

Design round only. Recommend **progress**: the button names the operation, so checking and saving are distinguishable even without motion. The edge is indeterminate, not a percentage. Spinner keeps the original label and puts the operation underneath.

[states.md](states.md) records the current branches and local capture index. Folder: `~/dev/utils/docket-prbuttons/.pi/design/docket-4kb.13/`. Twelve today captures under `current/` stay local. The four proposed pictures show checking, ready, saving, approved (no Undo exists), and blocked by conflicts, in that order.

## spinner

Change: pull-states-658
Image: https://github.com/rpmessner/docket/blob/0339f47106df15c02cbc6c93f7c236d3295c95d2/docket-4kb.13/pull-states-658/spinner.png?raw=true

Change: pull-states-1198
Image: https://github.com/rpmessner/docket/blob/0339f47106df15c02cbc6c93f7c236d3295c95d2/docket-4kb.13/pull-states-1198/spinner.png?raw=true

## progress

Change: pull-states-658
Image: https://github.com/rpmessner/docket/blob/0339f47106df15c02cbc6c93f7c236d3295c95d2/docket-4kb.13/pull-states-658/progress.png?raw=true

Change: pull-states-1198
Image: https://github.com/rpmessner/docket/blob/0339f47106df15c02cbc6c93f7c236d3295c95d2/docket-4kb.13/pull-states-1198/progress.png?raw=true

## Evidence and review

GPUI Session + Shell::shot, synthetic data, 2× capture reduced to logical pixels. All four local Git blob IDs matched the pinned commit. Inspected at full size. Pixel scan: at 658 the 112×32 and 158×32 slots start at x=356/476, y=358,607,856,1105,1354. At 1198 x=896/1016, y=315,564,813,1062,1311. Both options: 249 px pitch, 8 px gap, 12 px right inset. Labels, loader, check, edge and reason fit without collision or mid-glyph cropping. Fitts’s law: keep the whole 32 px desktop target stationary rather than shrinking to the loader.

UX review: fixed a clipped last card by widening the Decisions pane and sizing the whole window to the column (composition); removed the similar outline from disabled actions (affordance); replaced redundant progress copy with the effect of approval (density). No remaining hierarchy, colour or typography findings in the proposed rows. Brand lens not applicable (no brand files).

Throwaway commit `a78b6154fa7db168e36c906ba622b0f82d456b4d` vs `54801811124c59f3cb0c927a8e9f59c67fc37d3b`. Do not merge.

- Standards: fixed fixture lint findings including file creation, arithmetic and Arc cloning. No open critical/important findings.
- Spec: two options × two changes, real offscreen window, unchanged checklist. No open mockup findings. Reading with no rows has no action yet; ordinary screenshot loading is independent of approval. Remote approvals remain read-only.
- Risk: test-only presentation and scratch fixtures; no changed decision machine, records, public API, wire, concurrency or shared config. Static visuals do not establish production animation or duplicate-click protection. These and send-back/retry integration belong to the build after the pick.

Focused capture test passed for today and each option. Final focused Clippy `-p docket-window --tests --locked` clean, `cargo test -p docket-window --locked --lib pulls::decision` 2 passed, 0 failed; diff check clean. Main checkout `docket check` valid with unrelated claimed-ticket warnings. Full gate waived by t1fx for this mockup round. No desktop windows or terminals started, no Try it. Await owner pick.
