## Summary

Text in the window has a hierarchy: secondary text is clearly quieter than titles, and blue marks what you act on. From the outside design critique (point 9), confirmed in code and fresh captures first.

```diff
 fallback palette
-  primary #cdd6f4, secondary #bac2de      nearly the same
+  secondary #959bb4                        derived: blended toward the background until it reads as secondary
-  "closed / finished" = the accent blue
+  closed has its own tone, derived from the text colour

 titles in Go, Backlog and Answered
-  link blue at rest, like every button and link around them
+  primary text at rest (as on Board and List); underline and blue on hover; still open the ticket
 labels that do nothing ("Finished · 1 closed")
-  blue
+  secondary text
 unchanged: what the status colours mean, badges, focus rings, selection, the filled Mark go / Bring back buttons
```

The secondary tone is computed from whatever palette the desktop supplies, so it holds for light and dark themes. Tested floor: 4.5:1 against both the window and card backgrounds.

| Palette | Secondary | on window | on card | primary vs secondary |
|---|---|---:|---:|---:|
| Fallback | #959bb4 | 5.96 | 4.57 | 1.90 |
| Desktop dark | #a8aaad | 7.69 | 6.38 | 2.23 |
| Desktop light | #64677e | 4.91 | 4.56 | 1.44 |

## Try it

After the coordinator installs this: on the **Go** tab and **Backlog**, ticket titles are plain text and the blue things are the buttons. Hover a title: it underlines in blue, and clicking it opens the ticket without approving anything. Counts, dates and IDs are visibly quieter than titles.

## Evidence

- Theme tests fail on the old palette (primary and secondary too close) and pass now, for the fallback, a dark and a light desktop palette, a partial light palette and a low-contrast grey one.
- Rendered tests at 658 and 1198 check the clickable titles are still there.
- Gate: `scripts/gate.sh` exits 0 on this branch, which contains the integration tip (re-run by the coordinator).

Made-up data, offscreen captures. In each image the top row is before and the bottom row after; Board, Go, Backlog from left to right:

| Dark | Light |
| --- | --- |
| ![dark wide](https://github.com/rpmessner/docket/blob/5bc75d9d664ca143fb9958c4c184a894c8a07836/docket-2cn/dark-1198.png?raw=true) | ![light narrow](https://github.com/rpmessner/docket/blob/5bc75d9d664ca143fb9958c4c184a894c8a07836/docket-2cn/light-658.png?raw=true) |
| ![dark narrow](https://github.com/rpmessner/docket/blob/5bc75d9d664ca143fb9958c4c184a894c8a07836/docket-2cn/dark-658.png?raw=true) | ![light wide](https://github.com/rpmessner/docket/blob/5bc75d9d664ca143fb9958c4c184a894c8a07836/docket-2cn/light-1198.png?raw=true) |

- Since your first approval: merged the current integration tip, and fixed a compile error on that tip (the park edit returned nothing where the build-limit change now expects "changed or not"; one line in `coordinator/parking.rs`). The tip does not build until this or its sibling pull request merges. Gate exits 0 at this head.

**Not verified:**
- Only three palettes were rendered; your own theme is derived by the same rule but was not captured.
- On a palette with very little contrast, readability wins: secondary and closed can come out the same tone.
- "Titles are plain text until hovered" was the build's call, following Board and List. If you would rather titles stay blue, say so on this pull request.

## Merge Danger

**Door:** two-way

**Blast Radius:** medium

Every screen changes tone slightly, in every theme.

🤖 Generated with [Claude Code](https://claude.com/claude-code)
