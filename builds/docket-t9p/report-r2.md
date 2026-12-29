# docket-t9p report (round 2: build)

Captured: 4ec87cbd106159d0ea6c55792b26993bea784f27 982819fbc587005eaa506c278049dd38d2d1a7d6

## Fix
On the Graph, "unblocks N" now sits whole, muted, at the right end of the title line (option B). The top line holds the ID, the go label / "in review" and the status word. Card size and positions are unchanged.

`crates/docket-window/src/graph.rs`: new `card_unblocks` holds the label's hide rules (under 155 px wide, in review, Closed, Building, or 0 unblocked). `card_title` draws it (`flex_none`, muted) beside the shortening title and the open-build tail. `card_secondary` only includes it when `compact` (card under 27 px, no title row), so compact cards keep it in the header as before.

Commit: 982819fb on `fix/docket-t9p-blocks-label`.

## Tests (`input_tests/graph_unblocks.rs`)
- `unblocks_label_sits_whole_on_the_title_line`: on docket-n0r-style card `harbour-ep1.4` (long "Approved via" label, blocks one card) the ID is as wide as an unlabelled card's; the label is below the ID line, inside the card, at its right end, and the title ends before it. Red before the change (no label target; the old label rendered 23 px wide, clipped), green after.
- `unblocks_label_keeps_its_hide_rules`: no label on a Closed card, on a card that blocks nothing, or at the narrow Fit zoom.
- Supporting change: `open_zoomed_graph` is now `pub(super)` for reuse.

## Captures
Real window (`docket ui shot`), private headless Sway, scratch copy of the tickets, docket-n0r graph, 1600x900 light, 100% zoom. Before is a build of origin/main 4ec87cbd made outside the worktree; after is this branch.
- `docket-t9p/card-wide`: `before-card-wide.png`, `after-card-wide.png`
- `docket-t9p/header-closeup`: `before-header-closeup.png`, `after-header-closeup.png` (2x)
- Manifest: `builds/docket-t9p/evidence/manifest.json` (PNGs are beside it).

ux-critique: before, the labels read "locks 2", "blocks 1", "locks 4" tucked between the ID and the status word. After, the IDs and "Blocked" are whole, "unblocks 2 / 1 / 4" are whole and right-aligned, and the titles shorten with an ellipsis ("Merges follow the pro…"). Matches mockup B; no overlap; baseline of the title row and the label match.

## Gate
`cd ~/dev/utils/docket && timeout 7500 python3 ~/.agents/skills/dispatch/scripts/closeout.py gate docket-t9p --gate-timeout 7200 --gate 'nice -n 19 env CARGO_BUILD_JOBS=3 RUST_TEST_THREADS=3 scripts/gate.sh'` → `gates fix/docket-t9p-blocks-label: ok`, exit 0, at HEAD 982819fb.

## Review notes
- Standards: no new abstraction beyond one helper holding the hide rules (single source for both placements); no dead code; hit ids follow the `crate::hit!` pattern. fmt clean.
- Spec: all goals met. Unverified: compact-card placement has no test. A card under 27 px high is only reachable below about 46% zoom, where width is under 96 px, so the 155 px rule hides the label first; with the real camera the compact path cannot show the label and cannot be driven from a test. The code keeps today's header behaviour for it by structure (`compact` argument).
- Risk: render-only change; no persistence, wire or config. Hit ids exist in test builds only.
- Not checked: dark theme, other epics, 800 px width (label hidden there by the existing rule).
- Sibling docket-yxv touches graph.rs layout/routing; this diff stays in `card_secondary`, `card_title` and the new helper, so conflicts should be small.
- Cleanup: private Sway (PID 191181) stopped; before-src worktree removed; scratch rig left at `/var/tmp/docket-t9p-blocks-label/`.
