# docket-4kb.18 · Rail viewer mockups

Design only. Local throwaway commit `6fec7a6641f04e8969b230d4fca56939a1d07075` against `3bc6d6b97ec2b226d39d84adce152c8cbb89ff7c`. Do not merge. No scratch terminals or desktop windows. Folder: `~/dev/utils/docket-kitviewers/.pi/design/docket-4kb.18/`. All 14 proposed PNGs match the blobs at the coordinator's `pr-assets` commit `87c9989a9efe158d172f26e768d92e6fe1c31700`. The two local today-<width>.png files are baselines only.

## Design pack

Data: skipped, no table or column changes. State: skipped, no state table or event changes. Flows: skipped because both are unchanged. UI: success states below. No new loading, empty, partial or error copy. Keep existing unavailable-image, missing-pair, reader error and external-open feedback. No shortcut changes.

I recommend **toolbar**. The buttons stay above the document or picture and Close remains in the expected upper corner. **Dock** groups the same tools below the content, without covering it. Both use named Rail icon buttons with tooltips, a count between Previous and Next, segmented comparison controls and an external-open icon beside each comparison pane. The menu is a separate decision, not repeated under both options.

## toolbar → viewer-658
Picture, comparison, document:
Image: https://github.com/rpmessner/docket/blob/87c9989a9efe158d172f26e768d92e6fe1c31700/docket-4kb.18/viewer-658/toolbar-picture.png?raw=true
Image: https://github.com/rpmessner/docket/blob/87c9989a9efe158d172f26e768d92e6fe1c31700/docket-4kb.18/viewer-658/toolbar-compare.png?raw=true
Image: https://github.com/rpmessner/docket/blob/87c9989a9efe158d172f26e768d92e6fe1c31700/docket-4kb.18/viewer-658/toolbar-document.png?raw=true

## toolbar → viewer-1198
Image: https://github.com/rpmessner/docket/blob/87c9989a9efe158d172f26e768d92e6fe1c31700/docket-4kb.18/viewer-1198/toolbar-picture.png?raw=true
Image: https://github.com/rpmessner/docket/blob/87c9989a9efe158d172f26e768d92e6fe1c31700/docket-4kb.18/viewer-1198/toolbar-compare.png?raw=true
Image: https://github.com/rpmessner/docket/blob/87c9989a9efe158d172f26e768d92e6fe1c31700/docket-4kb.18/viewer-1198/toolbar-document.png?raw=true

## dock → viewer-658
Image: https://github.com/rpmessner/docket/blob/87c9989a9efe158d172f26e768d92e6fe1c31700/docket-4kb.18/viewer-658/dock-picture.png?raw=true
Image: https://github.com/rpmessner/docket/blob/87c9989a9efe158d172f26e768d92e6fe1c31700/docket-4kb.18/viewer-658/dock-compare.png?raw=true
Image: https://github.com/rpmessner/docket/blob/87c9989a9efe158d172f26e768d92e6fe1c31700/docket-4kb.18/viewer-658/dock-document.png?raw=true

## dock → viewer-1198
Image: https://github.com/rpmessner/docket/blob/87c9989a9efe158d172f26e768d92e6fe1c31700/docket-4kb.18/viewer-1198/dock-picture.png?raw=true
Image: https://github.com/rpmessner/docket/blob/87c9989a9efe158d172f26e768d92e6fe1c31700/docket-4kb.18/viewer-1198/dock-compare.png?raw=true
Image: https://github.com/rpmessner/docket/blob/87c9989a9efe158d172f26e768d92e6fe1c31700/docket-4kb.18/viewer-1198/dock-document.png?raw=true

## rail → menu-658 (separate pick, both widths)
Switch and Pin retain their words. Enter follows the highlighted row; Ctrl+C stays specific to copying selected text.
Image: https://github.com/rpmessner/docket/blob/87c9989a9efe158d172f26e768d92e6fe1c31700/docket-4kb.18/menu-658/rail-658.png?raw=true
Image: https://github.com/rpmessner/docket/blob/87c9989a9efe158d172f26e768d92e6fe1c31700/docket-4kb.18/menu-658/rail-1198.png?raw=true

## Verification and review

`RAIL=toolbar`, `dock`, `today` with `cargo test -p docket-window --lib --locked rail_windows -- --ignored`: one passed each. Real GPUI `Shell::shot` at 1×. All 16 PNGs unique and byte-identical on repeat. Synthetic Atlas: 36 tickets across six epics, 159-character title, 89-character epic, docket-dnc.37.17. `docket check` valid in main; unrelated docket-4bo.13 warning. Focused warning-denied Clippy passed. Coordinator waived full gate for mockups after it had started. That run stopped at docket-window: 499 passed, 2 failed, 1 ignored. Both failures asserted an exact 31 px menu row. Follow-up throwaway commit `bc3efa3` isolated the proposed 32 px height to captures. All 9 menu input tests then passed; fresh toolbar render passed and all 16 hashes remained unchanged. No full rerun per waiver. Account for the height assertions in docket-4kb.20, which also tracks the contrast finding.

Full-size inspection: 658×850 and 1198×850. No mid-glyph cuts, control collisions or overflow seen. At 658 the top row spans x=8–650; the comparison dock's controls span x=72–588 inside x=12–646. The lower chart ends at y=688 before the dock starts at 700. Wide comparison panes have a 12 px gap. Portrait clears the dock by 24 px at both widths. Document bars are 48 px high, inset 16 px; bottom bars end at y=802 before the footer at 818. Menus are 216×76 at (316,36) and (809,36), with two 32 px rows. Long List text uses the existing ellipsis.

UX: fixed composition and density issues by fitting whole list rows and moving the menu anchor off surrounding labels. Fixed the ambiguous square for Pin with Lucide Pin. Fitts's law: 32 px targets around 16 px art. Proximity: 4 px within tool groups, 12 px between groups. No additional hierarchy or typography issues in viewer controls. Brand lens skipped: no mood, voice or tokens file. **Open colour issue for the separate menu decision:** the selected Enter hint is about 4.3:1 (#9ca2bc on #343c54), below 4.5:1. Use foreground rather than muted on the selected row. This was measured after pinning; the pinned picture has not been replaced.

Standards: corrected non-atomic fixture exports, split oversized helpers, checked formatting and diff. Spec: mockups only; external buttons and segmented choices illustrate placement, not finished interactions. Risk: no new persistence, wire, public API, shared configuration or concurrency. No production behavior sign-off. Remaining: owner choices, then a separate implementation and keyboard/tooltip tests. No Try it for this round.
