# docket-yxv: Graph lines, option A (lines spread, arrivals join)

Design: docket-yxv docket-q-0b610fb5d632ec0c 3462c00aa35c089a4c1211789d31ae469d4dfd7dc51baa4989cb59f03cc12619 A: lines spread, arrivals join (mockup)

Built on the owner's second answer (A). My first commit (3fae2926) built B; the second (option A commit) replaces per-line arrivals and arrowheads with joined arrivals.

## Layout rule
- Each line has its own vertical lane in every gutter it bends in. The exception: the last bend of every line into one ticket shares that ticket's lane.
- Each line has its own height in every row it runs along (`Edge.levels`, half-steps from the row's center). Lines in one row that overlap in x differ by at least two half-steps. The exception: arrival runs into one ticket all run along the center and join into one arrow.
- Placement order: straight lines at the center; then the busiest card's outgoing lines (a ticket with one line out keeps it in the middle); then single runs, shifted to the nearest clear spot.
- Lines out of one card are stacked top to bottom in the order that keeps them from crossing: the upward ones by the x of their first turn, the downward ones in reverse.
- A straight line at the center splits its card's port: lines never hop over it.
- Lanes order: downward lanes leftmost, furthest down first; upward after, furthest up first.
- Heights scale 3 px per half-step up to six either side of the center; a busier row scales them down to fit the card (`diagram.rs` `offset`).
- Dashes are counted from the arrowhead, so dashed lines joining into one ticket put their dashes on the joined stretch exactly (`paint.rs`).
- Core: `crates/docket-core/src/graph/layout/route.rs` (new), `layout.rs` (`tracks` removed; paths feed `route`), `graph.rs` (`Edge.levels`, `tracks` is now a lane per line). `graph --json` gains `levels`; `tracks` keeps its type but a straight hop is now `None`.
- Window: `diagram.rs` (heights, lane count), `paint.rs` (dash anchor).

## Tests
- `graph::layout::tests::routed_dags` (proptest over random DAGs: lanes shared only into one ticket, no two lines share a stretch except the joined tail, lines out of one ticket never cross on the way out, straight hops keep their height).
- `no_two_lines_share_a_stretch_in_a_dense_fan`, `lines_out_of_one_ticket_start_at_their_own_heights`, `lines_into_one_ticket_join_into_one_arrival`, `a_ticket_with_one_line_out_keeps_it_in_the_middle`, `a_line_between_tickets_on_one_row_stays_straight`, `the_same_tickets_always_lay_out_the_same`.
- `graph::dashboard::tests::graph_places_isolates_last_and_routes_downward_bundles_first`: adjusted (a straight line needs no lane).
- Window: `graph::tests::largest_epic_routes_miss_every_card` (31 tickets) now also runs `check_apart`: no shared stretch except the joined tail, one end point per target; clearance at 25–300%.

## Captures
Private headless Sway (1600x900 wide, 800x900 narrow), the Graph tab at its opening camera. Data: a scratch copy of docket's own `tickets/`, where docket-nwi.11 is reopened and docket-nwi.22 closed, so the window opens on the busy ticket and its eight lines are open (solid) blockers; everything else is unchanged. Before is a build of cached `origin/main` (72d3ad76) outside the worktree; after is this branch. Crops of the graph only.
Change `docket-yxv/graph-lines`; main pair `before-nwi-wide-dark.png` / `after-nwi-wide-dark.png`; extras: `{before,after}-{nwi,n0r}-{wide,narrow}-{dark,light}.png` (the other 14). Manifest: `builds/docket-yxv/evidence/manifest.json`.

## Review notes
- Standards: arithmetic is saturating and no lint is allowed (the gate's clippy flagged 10 spots in the first draft; fixed). New module stays under the function-length limit.
- Spec (checklist): no shared stretch except joined arrivals — tested; joined stretch drawn once — dashes anchored at the arrowhead so they overlap exactly (open lines draw over closed ones as before); lines out never cross — tested on the way out (first run and first turn); one line out keeps the middle — tested; straight line stays straight — tested; same drawing every time — tested; clearance — existing test at 10 zoom levels plus `check_apart`.
- Risk (public wire format): `graph --json` gets a new `levels` field; `tracks` meaning changed (one lane per line, shared only into one ticket; a straight hop is `None` where it used to carry its target's lane). Consumers found: the CLI test and the window only.
- Unverified: the "merge on purpose below a readable zoom" case is not separately tested; below 45% lines are drawn thinner as before. At 25% the busiest row's lines sit under 2 px apart and read as one band.
- Captures: nwi.11's lines in the owner's real window are dashed, because that ticket is closed there; the scratch edit shows them solid. Dashed joined stretches are in the dark and light captures elsewhere in the same graph.

## Gate
Final gate passed at HEAD d746f900 (commits 3fae2926 option B, then option A, then the lint fix). Command, from the main checkout: `timeout 7500 python3 ~/.agents/skills/dispatch/scripts/closeout.py gate docket-yxv --gate-timeout 7200 --gate 'nice -n 19 env CARGO_BUILD_JOBS=3 RUST_TEST_THREADS=3 scripts/gate.sh'` -> `gates feat/docket-yxv-graph-lines: ok`. My private Sway and window are stopped; no test terminals left besides the finished gate terminals t84d and t84f.
