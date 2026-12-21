# Review every before/after pair in a pull request

**Recommend Paged.** Keep the current full-size comparison and extend the pager to every change. The card counts all 20 pictures and 10 pairs. Open it, step through one pair at a time, or jump to a named change. At 658 px the pair still stacks at readable size. Change List is better for scanning several changes quickly, but reading any of the narrow thumbnails takes another click.

## Body check

Remove the PR-specific picture-count cutoff. Use a **64 KiB UTF-8 PR-body budget**, checked before parsing, with an explicit size error rather than truncation. This is a proposed Docket limit, not a claim about GitHub's limit. The xg4.35 draft already has 20 picture references in just 6,333 bytes. A higher picture-count ceiling only moves the next failure; a body budget bounds text parsing without making the viewport decide what evidence can be published. Keep the 16-image limit for pictured design questions separate.

Keep the existing binding to approved change keys, capture refs and unique pinned pictures, and the locked approval recheck of every required side. In particular, `owner_ops::pull::design_evidence` also branches on the count; a 20-picture review must still require picture checks. Do not raise the amount decoded at once: keep per-picture size/dimension guards and a bounded working set. Coordinate the product build with `closeout.py`: the full 20-picture xg4.35 body should pass unchanged, but deleting or corrupting a required side must still fail. Test a valid pair after unrelated pictures too; no invisible prefix cutoff should remain. Measure live recheck time before shipping larger bodies rather than skipping any checks.

## Options and pictures

Local handoff: `~/dev/utils/pictures/.pi/design/docket-xg4.38`. [Design pack and local copies](evidence/design-pack.md). The pictures are SVG-rendered mockups using made-up Relay data. `before.png` reconstructs the current 16-picture behavior; it is not a native capture. All four normal change keys have one shared Before, filed with Paged. The partial example has no Before because its changes 9 and 10 cannot be reached today. Both options cover the same five keys.

**Suggested design question:** Open the Pull requests pictures for the made-up Relay PR. Would you rather flip through one large before/after pair at a time (**Paged**) or scroll named pairs and open one full-size (**Change List**)? Compare the entry buttons (`card-1198-dark`, `card-658-light`), the viewer at the start and end (`viewer-1198-dark`, `viewer-658-light`), and what happens when pictures fail or are still loading (`partial-658-light`). The Before pictures stop at 8 pairs; both options reach pair 10.

### Paged

- `card-1198-dark`: Before, Paged. The card stays compact and shows the total.

Image: https://github.com/rpmessner/docket/blob/39ce70bb044e2047208c550c2d84fb8b817b7b0b/docket-xg4.38/card-1198-dark/before.png?raw=true
Image: https://github.com/rpmessner/docket/blob/39ce70bb044e2047208c550c2d84fb8b817b7b0b/docket-xg4.38/card-1198-dark/paged.png?raw=true

- `card-658-light`: Before, Paged. Same button at narrow width.

Image: https://github.com/rpmessner/docket/blob/39ce70bb044e2047208c550c2d84fb8b817b7b0b/docket-xg4.38/card-658-light/before.png?raw=true
Image: https://github.com/rpmessner/docket/blob/39ce70bb044e2047208c550c2d84fb8b817b7b0b/docket-xg4.38/card-658-light/paged.png?raw=true

- `partial-658-light`: Paged. Retry the unavailable After right where it belongs; don't close the viewer or renumber the pair.

Image: https://github.com/rpmessner/docket/blob/39ce70bb044e2047208c550c2d84fb8b817b7b0b/docket-xg4.38/partial-658-light/paged.png?raw=true

- `viewer-1198-dark`: Before, Paged. Pair 1 of 8 becomes 1 of 10. The change name is a jump button above the pager.

Image: https://github.com/rpmessner/docket/blob/39ce70bb044e2047208c550c2d84fb8b817b7b0b/docket-xg4.38/viewer-1198-dark/before.png?raw=true
Image: https://github.com/rpmessner/docket/blob/39ce70bb044e2047208c550c2d84fb8b817b7b0b/docket-xg4.38/viewer-1198-dark/paged.png?raw=true

- `viewer-658-light`: Before, Paged. The same end-of-gallery state: pair 8 today, pair 10 proposed.

Image: https://github.com/rpmessner/docket/blob/39ce70bb044e2047208c550c2d84fb8b817b7b0b/docket-xg4.38/viewer-658-light/before.png?raw=true
Image: https://github.com/rpmessner/docket/blob/39ce70bb044e2047208c550c2d84fb8b817b7b0b/docket-xg4.38/viewer-658-light/paged.png?raw=true

### Change List

- `card-1198-dark`: Change List. **View 10 changes** opens the scrollable list.

Image: https://github.com/rpmessner/docket/blob/39ce70bb044e2047208c550c2d84fb8b817b7b0b/docket-xg4.38/card-1198-dark/change-list.png?raw=true

- `card-658-light`: Change List. The narrow card uses the same entry without preview thumbnails.

Image: https://github.com/rpmessner/docket/blob/39ce70bb044e2047208c550c2d84fb8b817b7b0b/docket-xg4.38/card-658-light/change-list.png?raw=true

- `partial-658-light`: Change List. Change 9 has a retry; change 10 is still loading. The available Before pictures stay visible in both rows.

Image: https://github.com/rpmessner/docket/blob/39ce70bb044e2047208c550c2d84fb8b817b7b0b/docket-xg4.38/partial-658-light/change-list.png?raw=true

- `viewer-1198-dark`: Change List. Rows 1–3 are visible; **Open comparison** goes to the existing full-size view. Closing returns to that row.

Image: https://github.com/rpmessner/docket/blob/39ce70bb044e2047208c550c2d84fb8b817b7b0b/docket-xg4.38/viewer-1198-dark/change-list.png?raw=true

- `viewer-658-light`: Change List. Scroll to the end and see both sides of changes 8–10 together.

Image: https://github.com/rpmessner/docket/blob/39ce70bb044e2047208c550c2d84fb8b817b7b0b/docket-xg4.38/viewer-658-light/change-list.png?raw=true

## Review notes

- **Standards — ready for a design pick.** The entire diff against `40833877` is one standalone SVG generator next to the affected module. It uses fake data and is not imported by the app or build. No Critical or Important findings. Product implementation standards and the final state-machine design are out of scope.
- **Spec — ready for a design pick.** Both options reach change 10, show both sides at 1198 dark and 658 light, and retain missing slots. The card stays an entry point, not a filmstrip. At 658, **Pull requests** starts too close to **Your steps**, and the gap before **Answered** is too wide in the published mockups. The mockup uses fixed tab offsets and omits some badges. The xg4.35 658 light native reference has a visibly larger gap before Pull requests, so this mockup is not evidence of the same problem in the current window. No tab changes proposed. Live focus, navigation, loading and approval were not tested.
- **Risk — not required on this diff.** No persistence, wire, API, shared config, or concurrency changes. For the future product diff, review the locked approval path and bounded picture loading together.

## Verification and handoff

- Throwaway branch `design/docket-xg4.38-pictures` is clean at `c159ab2265ace8f591a4617c9d6b1af2e8c05c50`. `git diff --check 40833877aa09603d4933ec455ff2bb578aa23583...HEAD` passed. Main-checkout `docket check` returned `valid: true`, no errors, existing warnings.
- Ran `python3 crates/docket-window/src/pulls/pictures-prototype.py .pi/design/docket-xg4.38` and the same command with the main-checkout evidence path. Inspected the rendered images. Verified 14 distinct PNGs, dimensions 1198×980 or 658×980 as named, byte-identical across both local copies. All 14 Git blob IDs match pinned `pr-assets` commit `39ce70bb044e2047208c550c2d84fb8b817b7b0b`.
- **Final gate command list:** empty per mockups-only Done when. No `closeout.py gate` invocation. No product build or Try it, preview, scratch windows, or child sessions. No push, PR, or merge from this build. The remaining work is the pictured pick, then a separate product build that proves 20 pictures pass, render, and cannot bypass review.
