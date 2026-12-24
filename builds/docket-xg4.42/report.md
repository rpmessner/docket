# Footer fit design round: docket-xg4.42

**Recommendation: Wrap.** Both options keep Start, Focus, the stalled chip, Check-ins and Limit distinct at the pictured widths. Wrap also keeps the reason work is waiting visible. The choice is in `docket-q-2aebe0f881676580`. No product change was published, and no Resume button was added.

- **Condense:** Keep one row and both coordinator actions fully labelled; use the existing Check-ins icon and tooltip and show only the running count inline.
- **Wrap:** Put coordinator status, its action and the stalled chip on the first row; put Check-ins, the running explanation and Limit on the second row in the same frame.

Design pack: `builds/docket-xg4.42/evidence/design-pack.md`. Prototype: `571a5e478badaeaa7d188045b68070459780cfaf`, based on `29730edbf4c0191cd17c404208c147a63857b16d`.

## Width sweep

I resized a real Docket window in private headless Sway with an Atlas fixture and a stub Herdr listing: one running build and one slot. I covered Start and epic Focus, each with and without one stalled ticket, plus fixture-only versions with the coordinator row omitted. The normal cases used the unmodified base executable. The no-row cases used the same renderer with only that row suppressed. I sampled 62 widths per normal case/theme and 71 per no-row case/theme, with an extra dark sweep around the observed changes. These are observed widths, not universal breakpoints: the running status alternates between `Approved work waits: limit reached` and the shorter `all slots busy`, and the two strings fit differently.

| Case | Text and controls, descending from 1198 px | First low-width Limit damage seen |
| --- | --- | --- |
| No row, no chip | With the short capacity string, it fits at 210 px and clips at 200 px. | 90 px: right outline and chevron cross the edge; text is cut at 70 px. |
| No row, stalled | Capacity string fits at 260 px and clips at 250 px. Stalled chip remains whole at 60 px; it crosses the frame at 50 px. | 150 px: right outline crosses the frame; text is cut by 120 px. |
| Start, no chip | With the long string, `No coordinator` and running text clip at 1000 px (both whole at 1020). They recover after the compact switch at 859 px, then clip again by 330 px. Short `Start` stays whole through 100 px; the right outline crosses at 90 px and text cuts at 80 px. | 170 px: outline and chevron cross the edge; text cuts at 150 px. |
| Start, stalled | Coordinator and running text clip by 1080 px with the long string (whole at 1100). Both clip in the direct 658 px captures; with the short string they fit at 650 px and clip at 640 px. The chip crosses the right frame at 130 px and is cut by 120 px. Start loses its right frame at 90 px and its text by 80 px. | 220 px: outline and chevron cross the edge; text cuts by 210 px. |
| Epic Focus, no chip | Long capacity text leaves too little room for the scope status by 950 px. Scope text recovers at 859 px; by 350 px the scope status is shortened again. The running line overlaps Focus by 240 px, even with no chip. | 200 px: outline/chevron cross the edge; text cuts at 180 px. |
| Epic Focus, stalled | Scope status shortens at 1080 px; the title is cut by 1020 px. With the long capacity text the stalled chip encroaches on Focus at 940 px, covers it at 900 and 860 px, and the compact row recovers at 859 px. At 658 px the long string cuts the epic text but not the Focus button. At 320 px the chip starts to cover Focus again and hides the label by 260 px; the chip itself crosses the edge by 50 px. | 240 px: outline and chevron cross the edge; text is cut by 220 px. |

Across the baseline cases Check-ins switches to an icon at 583 px and disappears at **373 px** (visible at 374). The documented 693/705 px historical **Builds** border cutoff did not reproduce on this base; the current **Limit** border was intact at 658 px in both themes and both scoped and Start cases. The native window accepted 10 px in this tiled Sway setup; 9 px did not produce a matching window width. Neither pictured option is intended to make a 10 px window usable. Both showed the controls at 240 px with their compact fallback. Decide and test a supported lower bound as part of the picked implementation; do not read the prototype breakpoints as final.

## Rendered critique

- **Hierarchy and typography:** Both keep Start and Focus next to their scope text and avoid smaller type. The stalled chip remains the warning accent without covering the action.
- **Composition:** Condense keeps the existing height. Wrap costs 43 px in Start and 33 px in epic Focus. Keep both rows inside one frame and wrap only when the full row does not fit. Proximity keeps running status and Limit together.
- **Color:** Neither option introduces a new palette or relies on color alone to express the stalled state. The existing Limit outline measures 3.67:1 against the dark footer and 3.28:1 against the light footer. No separate brand spec applies.
- **Density and affordance:** Condense moves the wait reason to hover and makes Check-ins harder to discover; if picked, show their labels and detail whenever they fit, and verify keyboard access to the detail. Wrap retains both at 658 and 900 px but moves Limit down; preserve its right alignment and tab order.

## Evidence and review

- **Verified:** Both native binaries built under `nice -n 19 env CARGO_BUILD_JOBS=3 /usr/sbin/mise exec -- cargo build -p docket-cli --locked`. Inspected both themes and both 658 px states, the 900 px Focus overlap, and compact 240 px samples. At 1198 px the cropped footer was pixel-identical in all eight comparisons (two variants × two themes × two scope states; ImageMagick `compare -metric AE` returned 0). Checked all 15 published blobs byte-for-byte against the pictured crops. No private Sway or Docket capture process remains.
- **Standards:** No open Critical or Important findings. Removed a redundant import and applied the repository's rustfmt layout. The clocked capture fixture owns and reaps only its own processes. No new state or event rules. Declined to judge production architecture for throwaway code.
- **Spec:** No open Critical or Important findings for a mockup round. Fixed the evidence gap by including the 900 px case that reproduces the Focus overlap today, while keeping the requested 658 px cases. Start, Focus, Check-ins, stalled and Limit reuse their existing controls. Declined to judge interaction equivalence, keyboard/accessibility behavior, forced colors and unpictured data states from stills.
- **Risk:** No persistence, wire format, public API, shared config or concurrency changes to the app. No production rollout or approval work in this branch.
- **Gates:** The brief lists no final gate for this throwaway design round. `cargo fmt --all --check`, `git diff --check` and `docket check` passed; docket reported existing main-checkout warnings. No test suite run. Capture terminals: `t666`, `t66g`, `t66k`, `t66m`, `t66p`, `t66s`, `t66x`, `t66y`, `t670`, `t67c`, `t67f`, `t67g`, `t67p` (all exited; no child agent sessions).

## Pictures

Folder: `~/dev/utils/docket-xg4.42-footer-fit/.pi/design/docket-xg4.42/`. `condense.png` is the one-row option; `wrap.png` is the two-row option. The shared wide reference is local only: `.pi/design/docket-xg4.42/wide-1198-dark/before.png` in the build worktree. The coordinator published the following 15 comparison crops, in evidence order:

Image: https://github.com/rpmessner/docket/blob/26cd26b925423f7c41b7aaaf86a71c0bee5cfc0b/docket-xg4.42/start-658-dark/before.png?raw=true
Image: https://github.com/rpmessner/docket/blob/26cd26b925423f7c41b7aaaf86a71c0bee5cfc0b/docket-xg4.42/start-658-dark/condense.png?raw=true
Image: https://github.com/rpmessner/docket/blob/26cd26b925423f7c41b7aaaf86a71c0bee5cfc0b/docket-xg4.42/start-658-dark/wrap.png?raw=true
Image: https://github.com/rpmessner/docket/blob/26cd26b925423f7c41b7aaaf86a71c0bee5cfc0b/docket-xg4.42/start-658-light/before.png?raw=true
Image: https://github.com/rpmessner/docket/blob/26cd26b925423f7c41b7aaaf86a71c0bee5cfc0b/docket-xg4.42/start-658-light/condense.png?raw=true
Image: https://github.com/rpmessner/docket/blob/26cd26b925423f7c41b7aaaf86a71c0bee5cfc0b/docket-xg4.42/start-658-light/wrap.png?raw=true
Image: https://github.com/rpmessner/docket/blob/26cd26b925423f7c41b7aaaf86a71c0bee5cfc0b/docket-xg4.42/epic-658-dark/before.png?raw=true
Image: https://github.com/rpmessner/docket/blob/26cd26b925423f7c41b7aaaf86a71c0bee5cfc0b/docket-xg4.42/epic-658-dark/condense.png?raw=true
Image: https://github.com/rpmessner/docket/blob/26cd26b925423f7c41b7aaaf86a71c0bee5cfc0b/docket-xg4.42/epic-658-dark/wrap.png?raw=true
Image: https://github.com/rpmessner/docket/blob/26cd26b925423f7c41b7aaaf86a71c0bee5cfc0b/docket-xg4.42/epic-658-light/before.png?raw=true
Image: https://github.com/rpmessner/docket/blob/26cd26b925423f7c41b7aaaf86a71c0bee5cfc0b/docket-xg4.42/epic-658-light/condense.png?raw=true
Image: https://github.com/rpmessner/docket/blob/26cd26b925423f7c41b7aaaf86a71c0bee5cfc0b/docket-xg4.42/epic-658-light/wrap.png?raw=true
Image: https://github.com/rpmessner/docket/blob/26cd26b925423f7c41b7aaaf86a71c0bee5cfc0b/docket-xg4.42/epic-900-dark/before.png?raw=true
Image: https://github.com/rpmessner/docket/blob/26cd26b925423f7c41b7aaaf86a71c0bee5cfc0b/docket-xg4.42/epic-900-dark/condense.png?raw=true
Image: https://github.com/rpmessner/docket/blob/26cd26b925423f7c41b7aaaf86a71c0bee5cfc0b/docket-xg4.42/epic-900-dark/wrap.png?raw=true
