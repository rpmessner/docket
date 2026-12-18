# Report: docket-xg4.1

Graph nodes now always lead with their ticket ID. Before the fix, nodes approved through their epic showed "Approved vi..." where the ID should be.

## Cause
The ID sat in a `flex_1` box, which starts at zero width. The approval label next to it kept its full text width. That label is "Approved via <epic>", from `go.rs` `wording()` for inherited Go. So the label took the row and the ID shrank to 0px. This happened at fitted zoom and also at 100%.

Reproduced at base d879aed5 with a new window input test using made-up data: "at 658px (33%), harbour-ep1.4 id box was crushed to 0px inside card 67px".

## What changed
- `crates/docket-window/src/graph.rs`:
  - The ID keeps its own width and has a hit target `node <id> id`.
  - A new `card_secondary()` puts "in review", the approval label and "unblocks N" in a group that only gets the space left over.
  - Only the approval label shortens with "…". "In review" and "unblocks N" stay whole, as before.
- Cards narrower than 155px (below about 74% zoom) hide all three labels. Before, that width rule hid only "unblocks".
- `crates/docket-window/src/input_tests/graph_input.rs`:
  - `graph_nodes_always_show_ticket_id_when_zoomed_out` runs at 658 and 1198 wide. At both the fitted zoom and 100%, each labelled node's ID must be no narrower than an unlabelled node's ID, minus 1px. At 100%, the approval label must start after the ID. At the fitted zoom, no approval label may show.
  - `graph_node_id_captures` saves shots only when `DOCKET_GRAPH_ID_SHOTS` is set.

Commits: 94a1ca41 (pi build), d27fdd03 (review fixes), 86c6b52f (merge of integration tip f7692f28, no conflicts).

## Design
The owner picked "Hide labels when zoomed out" in docket-q-98240eae5a86b93f: on cards narrower than 155px, "in review" and approval labels are hidden. The alternative was "Keep labels". An in-review card keeps its accent-colored border when its label is hidden. At 100% the labels show after the ID.

## Evidence
Captured: 6424850ba2a0b2bfa6d5fd8642c4fd55a492d6a7 0d337347cd5f63356c64592dfe018f0e40ebb6d7

Published comparison, 658 wide, fitted (33%): `~/dev/utils/docket/builds/docket-xg4.1/evidence/fitted-graph-before.png` (at 6424850b) and `fitted-graph-after.png` (at 0d337347).

Earlier captures, against base d879aed5 and d27fdd03, use `Request::Shot` and made-up "harbour" data, in `~/dev/utils/docket/builds/docket-xg4.1/captures/`:
- Fitted zoom, before (labels where IDs should be) and after (IDs):
  - `before-658.png`, `before-1198.png`
  - `after-658.png`, `after-1198.png`
- 100% zoom, before ("Approved via harbou…" in place of the ID) and after ("harbour-ep1.4 Appro… unblocks 1"):
  - `before-658-100.png`, `before-1198-100.png`
  - `after-658-100.png`, `after-1198-100.png`

Tests: the new test fails at base and passes at HEAD. `cargo test -p docket-window graph_`: 27 passed.

## Review
- **Standards:**
  - Fixed (Important): the pi commit had made "unblocks N" and "in review" cut themselves short with "…". I put them back to how they were before.
  - The tests follow the existing per-test seed and capture patterns. Nothing is open.
- **Spec:** every node leads with its ID at 658 and 1198, at fitted zoom and at 100%. Nothing is open.
- **Risk:** none. No persistence, wire format, public API or shared config changed.

## Remaining work (outside this ticket)
These belong to the needs-spec part of critique F5:
- the zoom floor on fitted graphs
- IDs still cut short when the card is narrower than the ID itself, as on base (for example harbour-ep1.6 at 33%)
- the Graph toolbar breadcrumb cut to a few characters

## Final gate
Ran from `~/dev/utils/docket` at HEAD 86c6b52f08878025c351ebd75a0e371b680f23b9 (after merging f7692f28; it also passed earlier at d27fdd03):

```
python3 ~/.agents/skills/dispatch/scripts/closeout.py gate docket-xg4.1 --gate "nice -n 19 env CARGO_BUILD_JOBS=3 RUST_TEST_THREADS=3 scripts/gate.sh"
check_gate docket-xg4.1: ok
gates fix/docket-xg4.1-graph-ids: ok
```

No terminals or child sessions were started.
