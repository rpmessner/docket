# docket-3v5 · Sign beside the state

List rows stay 44 px high. A green circle-check occupies a 15 px slot before the state. Its tooltip and accessible name say **Approved** or **Approved via <id>**. The count has an Approved legend. The priority slot is 18 px. Only hovering or focusing the epic name reveals the parent number and copy control. The approval tooltip opens to the left of the sign, not over the state.

## Try it

In the native window built from this branch, open Tickets → List at 658 and 1198 px. Find a child approved through its epic. Hover the check for the epic number. Click the check to read the ticket. Move away: the selected row retains its title and metadata. Move over the title and ticket number: neither triggers the parent reveal. Hover the epic name or tab to it, then use Copy number or Enter: the clipboard should contain the parent ID. Compare the state positions on P1 and P2 and toggle Building.

Headless replay in this worktree: `CARGO_BUILD_JOBS=4 RUST_TEST_THREADS=4 nice -n 19 mise exec -- cargo test --locked -p docket-window --lib -- list_sign parent_numbers list_id_selects` (5 passed). Native GPUI only; no browser, preview unit, owner, URL, database, seed command, walkthrough or video applies. No installation or relaunch.

## Evidence

Whole-window offscreen PNGs, reduced from 2×. Both sides use round three's 20 fictional rows with scratch-repository approvals and parents. Before is the integration base after the requested immediate merge of #218. The capture-only row injector is not in the product or permanent tests. All four files have distinct hashes, different from both mockups.

### narrow3 · 658 × 885

Before: /home/rpmessner/dev/utils/docket/builds/docket-3v5/evidence/narrow3/before.png
After: /home/rpmessner/dev/utils/docket/builds/docket-3v5/evidence/narrow3/after.png

### wide3 · 1198 × 886

Before: /home/rpmessner/dev/utils/docket/builds/docket-3v5/evidence/wide3/before.png
After: /home/rpmessner/dev/utils/docket/builds/docket-3v5/evidence/wide3/after.png

Differences from the picked images: the scratch model changes Local 2+ to 9+, alpha 1 to 8 and Decisions/Show decisions 1 to 8, shifting the controls slightly. The footer adds 8 stalled. No visible List difference: ImageMagick maximum absolute pixel difference was zero across the full width at y=130–839 narrow and y=90–844 wide. The live tooltip and parent reveal are not shown in the resting mockups. The two resting evidence pairs are unchanged. Re-rendered resting PNGs matched the earlier originals byte for byte at all three widths.

### Hover revision

New whole-window 2× captures in `/home/rpmessner/dev/utils/docket-listsign/.pi/final/`:

- `hover-{548,658,1198}.png`: Approved, left of the sign, centred on the row.
- `inherited-{548,658,1198}.png`: Approved via docket-lqi, same anchor. Both tooltip variants fit to the left even at 548; no flip needed. The opaque tooltip temporarily covers the end of the text column, not the state, priority or dates.
- `epic-{548,658,1198}.png`: parent reveal. At 658 and 1198 the ticket ID and dot remain before the whole parent ID and full Copy number button. At 548, the 193 px text column cannot fit the long pair even with an icon, so the parent and icon use the whole second line while revealed. At 590 the intermediate case fits both numbers and the bundled Files icon with the accessible name and tooltip Copy number.

## Measurements

Before, the first title started at y=286.5 in a row starting at 294.5 at 548. The third line overlapped the next title. #218 also reserved the hidden parent control's width plus a 12 px gap. At 658 two P1 state cells began at x=236 with `docket-lqi` and 396 without a parent: 160 px lost. The `docket-dnc.37` P0 title had only 37 px at 548, now 193. Board, Backlog and Work approvals still reserve inline space: measured 123 × 21.5 px for the `test-1` control on each at 658, before the surrounding gap. Those layouts were not changed.

Permanent tests use six rows with P0–P4, including Building `docket-dnc.37.17`, a 160-character title, 90-character epic and Changed 12d ago. At 548/658/1198 the check starts at 255/365/905, state at 282/392/932, priority at 366/476/1016 and dates at 396/506/1046. The parent overlay stays inside the metadata bounds at all three widths. Regression tests check the prefix boundary, button and parent bounds, keyboard traversal and copy, dismissal, and non-intersection of both tooltip variants with all six rows’ state, priority and date cells. The tests check 108 text layouts for single lines, vertical containment and at least 8 px clearance to the next column or right padding. They also check ellipses, direct and inherited Go, absent signs, tooltip bounds, accessible labels, count legend, clicks, copying, filtering and sorting.

## Standards

Reviewed locally against `3b661f4a68712a1a4203917d413e2d1c026f909b`, separating the merged #218 changes from this ticket's eight files. Fixed Clippy findings by extracting the title/metadata helper and using array chunks and explicit boundary assertions. Reused the approval wording, tooltip and copy handlers. The hover revision uses GPUI element state, measured text and saturating pixel arithmetic. No protected files or lint exceptions. No open findings.

## Spec

Fixed the third line and the parent-column shift. Follow-up review caught the row-wide trigger and pointer-positioned tooltip covering the state. Both now have permanent tests and fresh captures. Inspection of the 548 hover capture also caught clipped button borders; the List overlay now fits both borders inside the second line. Sort choices wrap as a group at 548. The other machine's List uses variable-height cards in `machines/view/tickets.rs`, not fixed-height rows with an approval note. Left it and the reader unchanged. No open findings.

## Risk

No persistence, wire, public API, shared configuration or concurrency changes in this ticket. The shared number renderer keeps the original inline mode for other callers. The cross-view copy test and List text selection test both passed. No open findings. Unrelated #218 behavior outside the shared List and number paths was not independently reviewed.

## Not verified

No live desktop, physical screen reader, macOS or manual keyboard traversal. Focus traversal and Enter were exercised headlessly. Hover captures preceded the #219 integration merge; both test modules passed again after the merge. The accessible name was checked on the GPUI AccessKit node. No child terminals or scratch windows opened. Hyprland listed only the existing normal-runtime Docket window. No remaining implementation work known; coordinator owns publication and ticket close.

## Commits and final gate

Fast-forward to `36b32670b27d0f91d8d89bbf427ad718741427bb` (#218), then `07e672824ace8c4861734122964fb75367d2d053` (docket-3v5), `9652c9df6e914d5bca00b6e237d438f3adff89bc` (hover revision), and `6c1aa93a91f01436f5adc885c299ddfc09717095` (merge #219; kept both test module declarations in the only conflict). Clean worktree, no push.

`CARGO_BUILD_JOBS=4 RUST_TEST_THREADS=4 nice -n 19 scripts/gate.sh` exited 0. Format, Clippy, workspace tests (window 457 passed, 0 failed, 0 ignored), advisories, bans, licenses, sources and platform boundary passed. `lint floor ok (68 entries, 6 crates)`; `text guard ok (807 tests, 0 expectations)`; Python `Ran 10 tests`, `OK`. Log: `.pi/gate-219.log`. The CLI question fixture printed missing evidence and recommendation warnings; no compiler or Clippy warnings. Main-checkout `docket check`: valid, no errors; unrelated docket-4bo.13 claimed but idle warning.
