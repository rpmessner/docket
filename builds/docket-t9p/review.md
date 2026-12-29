# Review: docket-t9p

Coordinator t805, 2026-12-25. `report-r2.md` (round 1 was the design round), head `982819fb`. Accepted.

- Matches the picked option B: "unblocks N" sits whole, muted, right-aligned on the title line; ID and status word whole on the top line; titles shorten with "…". Card size and positions unchanged. Captures at base 4ec87cbd and head 982819fb.
- One helper (`card_unblocks`) holds the hide rules for both placements: under 155 px, in review, Closed, Building, nothing unblocked. Compact cards (no title row) keep the label in the header, by the `compact` argument; the builder notes that path can't be reached with the real camera, since the 155 px rule hides the label first, so it has no test. Accepted.
- Tests: `unblocks_label_sits_whole_on_the_title_line` (red before, the old label rendered 23 px wide), `unblocks_label_keeps_its_hide_rules`.
- Not checked: dark theme and other epics; render-only change.
- Sibling docket-yxv (#610) also changes `graph.rs` (layout and routing); the second to merge may need a small conflict fixed.
- Gates: gate.sh ok at 982819fb. Publish reruns it.
