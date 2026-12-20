# Timeline mockups · docket-xg4.30

**Recommendation: Quiet bars.** Short No activity bars leave more space around commits and dots, especially at 658px. Ruled cells is the alternative if you prefer a uniform-height grid.

## Changes and options

- **Shared layout:** Titles start at the same x. The ticket ID, status and `Approved` or `Approved via docket-2ht` appear on line two. The header is one line: `Commit`, `Idle`, `No activity`, `• Event`. The old day numbers **and** `Dec 6–19` range leave the header under the approved legend-only spec. Dates appear only in the day tips. The `¹` tip reads `¹ One commit: idle since last note or creation`.
- **Day cells → Quiet bars:** No activity is a short gray bar. Commit is a full-height blue tile with rounded corners; Idle is a warm square-cornered tile with a short vertical tick. An event is a centered dot, distinct from the Idle tick.
- **Day cells → Ruled cells:** No activity is full height, with two horizontal rules. Commit and Idle have the same shape cues as in Quiet bars. The rules make the neutral state distinct without relying on hue, at the cost of more grid texture.

The date span, tickets, row order and event rules are unchanged. At 658px, room for the full approval narrows the chart: the 14-day fixture renders in 12 buckets. A grouped tip names the range and the exact dates of its events. No copy changes suggested for this round.

## Pictures

Native Docket windows in headless Sway at 1198×800 and 658×800 with the same made-up repository. Local folder: `~/dev/utils/timelinerows/.pi/design/docket-xg4.30/`. The matching design pack is `builds/docket-xg4.30/evidence/design-pack.md` in the main checkout.

Before · 1198 dark  
Image: https://github.com/rpmessner/docket/blob/a1bdded512c73abbd517fd1d5aaf0f83c45b97d4/docket-xg4.30/day-cells/before.png?raw=true

Quiet bars · 1198 dark  
Image: https://github.com/rpmessner/docket/blob/a1bdded512c73abbd517fd1d5aaf0f83c45b97d4/docket-xg4.30/day-cells/quiet-bars.png?raw=true

Ruled cells · 1198 dark  
Image: https://github.com/rpmessner/docket/blob/a1bdded512c73abbd517fd1d5aaf0f83c45b97d4/docket-xg4.30/day-cells/ruled-cells.png?raw=true

Quiet bars · 658 dark  
Image: https://github.com/rpmessner/docket/blob/a1bdded512c73abbd517fd1d5aaf0f83c45b97d4/docket-xg4.30/dark-658/quiet-bars.png?raw=true

Ruled cells · 658 dark  
Image: https://github.com/rpmessner/docket/blob/a1bdded512c73abbd517fd1d5aaf0f83c45b97d4/docket-xg4.30/dark-658/ruled-cells.png?raw=true

Quiet bars · 1198 light  
Image: https://github.com/rpmessner/docket/blob/a1bdded512c73abbd517fd1d5aaf0f83c45b97d4/docket-xg4.30/light-1198/quiet-bars.png?raw=true

Ruled cells · 1198 light  
Image: https://github.com/rpmessner/docket/blob/a1bdded512c73abbd517fd1d5aaf0f83c45b97d4/docket-xg4.30/light-1198/ruled-cells.png?raw=true

Quiet bars · 658 light  
Image: https://github.com/rpmessner/docket/blob/a1bdded512c73abbd517fd1d5aaf0f83c45b97d4/docket-xg4.30/light-658/quiet-bars.png?raw=true

Ruled cells · 658 light  
Image: https://github.com/rpmessner/docket/blob/a1bdded512c73abbd517fd1d5aaf0f83c45b97d4/docket-xg4.30/light-658/ruled-cells.png?raw=true

Day tip · Quiet bars · `Dec 10, 2026 · Commit · Last note`  
Image: https://github.com/rpmessner/docket/blob/a1bdded512c73abbd517fd1d5aaf0f83c45b97d4/docket-xg4.30/day-tip/quiet-bars.png?raw=true

## Contrast

**Reading used:** each fill is at least 3:1 against the row and the 3px row-colored gap it touches. The dot is at least 3:1 against its own fill. The three fills do not touch one another. Every fill pair is below 3:1, so all three states have non-color cues in both options. Requiring all four tones (the three fills plus row) to have pairwise 3:1 contrast would require 27:1 end to end, above the 21:1 maximum.

WCAG relative luminance from captured colors and the kit's hover/selection colors. Each fill column lists `legend background / row and gap / hover row / selected row`. Ratios are `:1`.

| Option | Theme | Commit | Idle | No activity | Dot on Commit / Idle / No activity |
|---|---|---|---|---|---|
| Quiet bars | Dark | 10.84 / 9.72 / 6.79 / 6.03 | 8.89 / 7.97 / 5.57 / 4.95 | 6.76 / 6.06 / 4.24 / 3.76 | 12.50 / 10.26 / 7.80 |
| Quiet bars | Light | 9.06 / 8.28 / 6.21 / 5.90 | 7.36 / 6.73 / 5.04 / 4.79 | 4.80 / 4.39 / 3.29 / 3.13 | 10.24 / 8.32 / 5.43 |
| Ruled cells | Dark | 11.82 / 10.60 / 7.41 / 6.57 | 9.14 / 8.20 / 5.73 / 5.08 | 6.15 / 5.52 / 3.86 / 3.42 | 13.63 / 10.54 / 7.10 |
| Ruled cells | Light | 10.59 / 9.68 / 7.26 / 6.90 | 7.90 / 7.22 / 5.41 / 5.14 | 4.87 / 4.45 / 3.34 / 3.17 | 11.97 / 8.93 / 5.51 |

| Option | Theme | Commit–Idle | Commit–No activity | Idle–No activity |
|---|---|---|---|---|
| Quiet bars | Dark | 1.22 | 1.60 | 1.31 |
| Quiet bars | Light | 1.23 | 1.89 | 1.53 |
| Ruled cells | Dark | 1.29 | 1.92 | 1.49 |
| Ruled cells | Light | 1.34 | 2.17 | 1.62 |

## UX critique

- **Hierarchy and composition:** The before image staggers title starts on direct and inherited approvals. Both options fix the left edge and show the first title 91px sooner at 1198. Ruled cells' repeated lines compete with the titles at narrow width; use Quiet bars' 8px neutral mark to reduce the weight.
- **Typography:** The two lines keep titles prominent and approval legible. The first draft clipped approval; the pictures show the complete label on both widths. The metadata uses the existing small-text scale. Long IDs, statuses and epic names need a production check so truncation doesn't remove meaning.
- **Color:** The ticks, short bars or rules, and solid tiles mean the states remain distinguishable by shape. These ratios cover the two pictured kit palettes, not arbitrary Omarchy themes.
- **Density:** One line replaces four in the baseline. Giving approval room costs two columns in the narrow fixture. Grouped tips keep exact event dates, but the header no longer lets you scan the range without hovering. That is a consequence of the approved spec, not a difference between options.
- **Affordance:** Both tips work with the pointer. The small superscript and short neutral bar give little indication that they reveal details. Before production, verify keyboard and non-hover access to the same information. Neither option adds a primary action. Brand lens skipped: no `mood.md`, `voice.md` or `tokens.md` found.

## Review and verification

- **Standards:** Removed a redundant import and kept the prototype opt-in. The runner isolates Home, Git history, Wayland and Docket state. No new workflow machine, public API, persistent format or shared config. Production packaging standards are outside this throwaway review.
- **Spec:** Fixed clipped approvals and added exact per-event dates in grouped tips. The pictured commit-plus-note keeps one dot and names both in its tip. No remaining blocking spec finding for the pictures. Custom themes, production keyboard access and extreme metadata lengths were not verified. Remote Timeline is unchanged and was not pictured.
- **Risk:** No separate axis triggered. The only writes from the capture runner were to its scratch repository, compositor state and designated images.
- **Build:** `CARGO_BUILD_JOBS=4 CARGO_BUILD_WARNINGS=deny nice -n 19 /usr/sbin/mise exec -- cargo build -p docket-cli --locked` completed without warnings. `scripts/timeline_prototype.py` checked the running window's reported width, height and screen. I inspected all 10 renders and opened both types of tip using a headless virtual pointer. The grouped tip showed `Created (Dec 6, 2026)` and `Status since (Dec 6, 2026)` in the Dec 6–7 bucket. Final wide day-tip and narrow ruled-cell recaptures had zero differing pixels against the pinned pictures.
- **Final gate:** No formal gate was listed for this design round. `/usr/sbin/mise exec -- cargo fmt --all --check` and `git diff --check 793ad20291e89ba9098e58b966c2a83f140f1ef5...HEAD` passed at `2b3189fc55eaff7701a841b770fdc3efa3fe8359`. Main-checkout `docket check` returned `valid: true` with unrelated existing warnings. All 10 PNG hashes match the pinned asset commit. The worktree is clean; no scratch windows remain. No interactive test sessions were launched. Finished command terminals: `t379`, `t37j`, `t37n`, `t37v`.

The source commit stays on the throwaway design branch. Remaining work: owner picks an option, then the product implementation and window tests happen separately.
