# docket-su5 — design round only

**Same tabs** matches Board most closely. **Inline counts** fits one more pending tab in the default split. Both keep all five names, order, 35 px height, 12.5 px text, selected surface and existing whole-tab arrows. Both show all five at 658. At 1198 the Decisions pane is about 420 px, so neither shows all five simultaneously.

## Why the button clips

Before changing the layout I rendered `Coordinator: docket` with a fake live coordinator. At 240 logical pixels both ends of the text were cut, including the leading C; at 260 the padding collapsed; at 280, 658 and 1198 the short label was intact. See local `.pi/probe.png` (240/260/280). I reproduced the mechanism, not the owner's exact desktop conditions.

`view.rs::footer` gives status the remaining width (`flex_1`, `min_w_0`) after Builds, gaps and padding. `connection.rs::connection_controls` caps the button at that width and applies `truncate()` to the container. `button_frame` centers the nonwrapping text. When the label outgrows the box, centering puts its start outside the clipping edge. Separately the 32 px button fills a 32 px bar with a top border, leaving no vertical clearance. Both pictures use a nonshrinking 24 px button with 10 px side padding, retaining `Coordinator:` and shortening `form-engine-playground` to `form-en…ground`. The real build should measure available text space, not hard-code the fixture.

## Design pack

Data: skipped, no table or column changes. State: skipped, no state table or event changes. Flows: skipped because both are unchanged.

UI: `view/panes.rs::tab` at 9babb24 explicitly overrides the five labels to 28 px pills. Removing that exception and matching the ticket row's bottom padding joins the selected surface to the pane. Far-machine Tickets/Decisions already use the shared tab style. No new loading, partial, empty or error copy. The pictures show connected status and all five selections with synthetic counts. The 12 is shown literally as requested; production's shared badge currently caps at 9+. Confirm the display policy before implementation.

## Evidence

Folder: `/home/rpmessner/dev/utils/docket-tabs-round/.pi/design/docket-su5/`. Each change below pairs **Same tabs** (`same.png`, chips, 13 px sides) then **Inline counts** (`inline.png`, plain counts, 5 px sides). Each PNG combines the tab and footer crops from one offscreen GPUI render, omitting intervening body content. No live window or real project data.

### questions — 1198, Questions, docket
Image: https://github.com/rpmessner/docket/blob/d85507a1178e670a4eb90263be564e22a286ae7d/docket-su5/questions/same.png?raw=true
Image: https://github.com/rpmessner/docket/blob/d85507a1178e670a4eb90263be564e22a286ae7d/docket-su5/questions/inline.png?raw=true

### steps — 1198, Your steps, long name
Image: https://github.com/rpmessner/docket/blob/d85507a1178e670a4eb90263be564e22a286ae7d/docket-su5/steps/same.png?raw=true
Image: https://github.com/rpmessner/docket/blob/d85507a1178e670a4eb90263be564e22a286ae7d/docket-su5/steps/inline.png?raw=true

### pulls — 1198, Pull requests, docket
Image: https://github.com/rpmessner/docket/blob/d85507a1178e670a4eb90263be564e22a286ae7d/docket-su5/pulls/same.png?raw=true
Image: https://github.com/rpmessner/docket/blob/d85507a1178e670a4eb90263be564e22a286ae7d/docket-su5/pulls/inline.png?raw=true

### work — 1198, Work approvals, docket
Image: https://github.com/rpmessner/docket/blob/d85507a1178e670a4eb90263be564e22a286ae7d/docket-su5/work/same.png?raw=true
Image: https://github.com/rpmessner/docket/blob/d85507a1178e670a4eb90263be564e22a286ae7d/docket-su5/work/inline.png?raw=true

### answered — 1198, Answered, long name
Image: https://github.com/rpmessner/docket/blob/d85507a1178e670a4eb90263be564e22a286ae7d/docket-su5/answered/same.png?raw=true
Image: https://github.com/rpmessner/docket/blob/d85507a1178e670a4eb90263be564e22a286ae7d/docket-su5/answered/inline.png?raw=true

### narrow — 658, native Decisions view, Questions, docket
Image: https://github.com/rpmessner/docket/blob/d85507a1178e670a4eb90263be564e22a286ae7d/docket-su5/narrow/same.png?raw=true
Image: https://github.com/rpmessner/docket/blob/d85507a1178e670a4eb90263be564e22a286ae7d/docket-su5/narrow/inline.png?raw=true

### history — 658, native Decisions view, Answered, long name
Image: https://github.com/rpmessner/docket/blob/d85507a1178e670a4eb90263be564e22a286ae7d/docket-su5/history/same.png?raw=true
Image: https://github.com/rpmessner/docket/blob/d85507a1178e670a4eb90263be564e22a286ae7d/docket-su5/history/inline.png?raw=true

## Standards

Reviewed 9babb24f73a3c7a011eb3f41b845677c18737107...9a87bf338cad57cf9eeeb5b9fc8f8ba8379964bb. Throwaway window prototype and capture fixture only. Removed redundant qualifications. No protected files or suppressions. Do not merge the fixed fixture values or environment switch.

## Spec

No open critical or important design findings. Typography, hierarchy and alignment match the ticket tabs. Fixed a stray body fragment in the crops. Density tradeoff: chips show three initial tabs in the split, inline shows four. Arrows retain hidden pending totals. Minor color/affordance caveat: the inherited selected surface is subtle (~1.1:1 against chrome); the brighter medium-weight label also marks selection. No palette changes proposed. Brand lens skipped: no brand reference files. No change to interaction requested or verified.

## Risk

No persistence, wire, public API, shared configuration or concurrency changes. Pictures do not prove arbitrary names or constrained desktop layouts. Recheck at the owner's actual available width in the product build.

## Final checks and remaining work

- `cargo test --offline --locked -p docket-window --lib su5_render` used only as an offscreen capture harness: four final runs, each 1 passed, 0 failed, 396 filtered. No product suite or full product gate per mockup-only brief.
- `cargo fmt --all --check` and `git diff --check` passed. Main `docket check`: valid, zero errors, unrelated ticket warnings.
- Inspected all 14 images; 14 unique PNGs matched the coordinator's pinned Git blobs byte for byte. No scratch terminals or windows to retire.
- Coordinator: collect the owner's choice, retire this prototype, then build separately. No product deployment, PR or ticket close.
