# docket-yxv round 3: tighter capture crops

Design: docket-yxv docket-q-0b610fb5d632ec0c 3462c00aa35c089a4c1211789d31ae469d4dfd7dc51baa4989cb59f03cc12619 A: lines spread, arrivals join (mockup)

## What changed
- Recropped all 16 pictures in `~/dev/utils/docket/builds/docket-yxv/evidence/` from the original raw captures (no recapture). Each is cropped to the graph's cards and lines plus a 12 px margin, using one crop box per before/after pair and theme so the two line up. Where lines run off the window's graph area (top and right edges, left edge of the narrow n0r), the picture stops at that edge instead of adding empty margin.
- Sizes: nwi wide 881x574 (was 1584x574), nwi narrow 709x495, n0r wide 1330x274, n0r narrow 739x187.
- Basenames and `manifest.json` unchanged.
- No code change and no commit this round, so no gate rerun. HEAD is still the round-2 head that passed the gate (`gates feat/docket-yxv-graph-lines: ok`).

## Captures
The data in every picture is a scratch copy of docket's own tickets with docket-nwi.11 reopened and docket-nwi.22 closed, so the window opens on the busy ticket and its eight lines show as open (solid) blockers; nothing else is changed. Before is a build of `origin/main` (72d3ad76), after is this branch; same window size, theme and data for each pair.

## Review notes
- Checked the recropped nwi wide dark (after) and n0r narrow light (before) by eye: cards, lines and the eight lines out of docket-nwi.11 are all in frame; no window controls or notes are in any crop.
- Unverified beyond that: I did not open every one of the 16 at full size.
