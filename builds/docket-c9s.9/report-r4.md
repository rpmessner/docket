# docket-c9s.9: round 4 recapture

Captured: d1d3a1c422bf105c9dd77117cd6b3c0012752c4c 72538a3880ea7b21ce6d4fe1447c46f014a7fa0d

Merged `origin/main` without conflicts or manual edits. Replaced [the manifest](evidence/manifest.json) and all twelve PNGs. Verified each file against the staged round 4 capture. The unchanged `.pi/capture.py` ran in private headless Sway with the same fictional Atlas tickets, recording Herdr stub, themes, widths and crops.

## After vs. accepted round 3 After

`magick compare -metric AE` gave the fractional values below. A separate byte comparison of the 8-bit RGB pixels counted and located every difference. The prior files matched the round 3 captures byte-for-byte before replacement.

| Change | AE | Exact changed pixels | Caused by main? |
| --- | ---: | --- | --- |
| `board-tab-1198-dark` | 11.434 | 171: 57 per Building glyph | No |
| `board-tab-658-light` | 21.3359 | 195: 65 per Building glyph | No |
| `graph-shift-tab-1198-dark` | 13.0013 | 206: 57 and 149 in the two Building marks | No |
| `graph-shift-tab-658-light` | 20.6719 | 310: 151 and 135 in the Building marks, 24 in the moving dependency dot | No |
| `board-card-1198-dark` | 11.9556 | 177: 59 per Building glyph | No |
| `board-card-658-light` | 15.2771 | 171: 57 per Building glyph | No |

The two runs sampled different frames of existing animations: the three rotating Board glyphs (header and two cards), Graph’s rotating glyphs and pulsing rings, and the moving dot on the light Graph edge. Zero pixels differed outside those regions, including the shortcut, focus ring, tooltip and labels. The merge changed no `docket-window` files. The Before comparisons showed only the same animations.

## Review notes

- **Standards:** The diff against current main still contains only the reviewed `graph.rs`, `open_build.rs` and `input_tests/open_build.rs`. `git diff --check origin/main...HEAD` passed; the worktree is clean. `docket check` reported valid, no errors, 11 warnings.
- **Spec:** The Board and Graph keyboard replay passed at both widths. One Enter recorded two calls on main and one on merged HEAD in all four cases. The first After attempt caught a shared Cargo target cache reusing the Before binary. I discarded that attempt, cleaned the CLI, window and core packages, verified their compilation from the merged worktree and distinct binary hashes, then recaptured all six After images successfully. For future captures, isolate build outputs or clean the local packages between revisions.
- **Risk:** No new branch-specific public API, persistence, wire, shared config or concurrency change. No live Herdr action. All recorded Sway and app PIDs exited. Hyprland was unavailable in this session; only the private compositor was used.

Exited scratch terminals: `t7m3`, `t7m4`, `t7m5`, `t7m6`. No gate or push this round; publish owns the gate.

## Try it

Native only, no browser preview or video. Tab from a Board card to the local terminal icon, then to the next card. Shift+Tab returns to the icon. On Graph, Tab from batch approval through the toolbar to the icon. Both panes show “Open build in Herdr” on one line. Enter opens the build once. The capture script seeds its own temporary repo; the verified binaries are `.pi/r4/docket-before` and `.pi/r4/docket-after`.
