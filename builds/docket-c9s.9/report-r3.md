# docket-c9s.9: recapture after merging main

Captured: 178db9e8f56b7ed44f3cf5523db252f2f4bf4dd9 6ae58ba86b34cbd0003f9b04c0252bb28d5563e8

Merged `origin/main` with the requested title, without conflicts or manual edits. Replaced the twelve PNGs listed in [the manifest](evidence/manifest.json), retaining the six change keys and absolute paths. Both revisions were built from their pinned sources and replayed with the unchanged `.pi/capture.py` in private headless Sway, using the same fictional Atlas data, widths, palettes, and crops as the accepted build.

## New After vs. accepted After

`magick compare -metric AE accepted.png recaptured.png null:` returned the values below. Because this ImageMagick build reports fractional AE values, the next column independently counts exact RGB differences and accounts for every pixel by region.

| Change | ImageMagick AE | Exact changed pixels, by region | Caused by main? |
| --- | ---: | --- | --- |
| `board-tab-1198-dark` | 26.9412 | 177: 59 in each of the three Building glyphs | No |
| `board-tab-658-light` | 13.8052 | 165: 55 in each of the three Building glyphs | No |
| `graph-shift-tab-1198-dark` | 27.4405 | 350: 155 and 163 in the two Building node marks; 32 in the dependency-line marker | No |
| `graph-shift-tab-658-light` | 23.3961 | 334: 151 and 159 in the two Building node marks; 24 in the dependency-line marker | No |
| `board-card-1198-dark` | 24.9608 | 201: 67 in each of the three Building glyphs | No |
| `board-card-658-light` | 12.2641 | 156: 52 in each of the three Building glyphs | No |

Each differing pixel belongs to an existing animation: Board’s rotating Building glyphs, or Graph’s pulsing Building marks and moving dependency-line dot. The new captures sampled different frames. None of those renderers changed in the merge, and the old/new Before comparisons also differed only in those animated elements. No new differences in focus, tooltip, text, geometry, or crop versus the accepted build. The 658-light Graph crop is 568×201, as in the accepted build; the original prototype used 552×172. That framing difference predates this round.

## Review notes

- **Standards:** The merge added no branch-specific edits. The published diff against current main remains the reviewed Graph tab groups, scoped shortcut tooltip/activation, and input tests. `git diff --check origin/main...HEAD` passed; worktree clean.
- **Spec:** The unchanged native replay passed Board forward and reverse, Graph batch-to-toolbar-to-shortcut and reverse, and the single-Enter check. At both widths and on both panes, Before recorded two stub focus calls and After recorded one. The focus treatment matches the accepted build outside the animation frames above.
- **Risk:** No branch-specific persistence, public API, wire, shared config, or concurrency change in this round. The native check used a recording stub, not live Herdr.

No gate or push this round, per brief. All four scratch terminals exited (`t7k4`, `t7k5`, `t7k6`, `t7kg`); the recorded Sway and docket processes are gone.

## Try it

Native only; no preview unit, browser URL, walkthrough JSON, or video. In an installed window, Tab from a Board card with a local build to its terminal icon. Look for the focus ring and the one-line “Open build in Herdr” tooltip. Tab moves to the next card and Shift+Tab returns to the icon. On Graph, Tab from batch approval through the toolbar to the icon. On either pane, one Enter opens the build once. The private replay used `.pi/capture.py` with `.pi/r3/docket-before` and `.pi/r3/docket-after`; the script seeds its own temporary Atlas repo.
