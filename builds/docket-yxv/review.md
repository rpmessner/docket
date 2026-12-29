# Review: docket-yxv

Coordinator t805, 2026-12-25. Rounds 2 and 3 (round 1 was the mockups question); head `d746f900`. Accepted.

- Built on the owner's second answer, option A (the first build commit made B; A replaced it after the question was reopened and answered again).
- Layout: each line gets its own lane per gutter and its own height per row, except that lines into one ticket join on their last bend and arrive as one arrow. Lines out of one card are stacked so they don't cross. A single line out stays in the middle; straight hops stay straight. Dashes are counted from the arrowhead, so a joined dashed stretch stays dashed.
- Tests: a proptest over random graphs plus six named cases, and the window's clearance test extended with a no-shared-stretch check at 25–300%.
- Captures: checked before and after for docket-nwi wide dark, docket-n0r wide light and docket-nwi narrow dark; round 3 recropped all 16 tightly. Data is a scratch copy of docket's tickets with docket-nwi.11 reopened and docket-nwi.22 closed.
- Wire: `docket graph --json` gains `levels`; `tracks` is now a lane per line. Readers: the CLI test and the window.
- Found in the captures, already on main: "blocks N" is cut to "locks N" on blocked cards; filed as docket-t9p.
- Gates: gate.sh ok at d746f900. Publish reruns it.
