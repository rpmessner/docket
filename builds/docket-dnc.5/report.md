# docket-dnc.5 — graph data

Ready for coordinator verification. Clean `feat/docket-dnc.5-graph-data`, base `a68cecf910afca1ca3ea192a0d9fe86ec29d78c4`. Commits `4a5fd8e` core layout and CLI, `a853f64` Herdr, `d82e349` review fixes. Hooks passed. No publication, ticket edits, dependency changes or lint exceptions.

## Contract

`docket graph --json [<epic>]` returns `{root, epics}`. Each nonempty epic contains `id`, `title`, `status`, `nodes`, `edges`. Nodes flatten the ticket plus `state`, `layer`, `row`, `unblocks` (nonclosed dependents across the repo), `docs` (sorted build folder entries, including evidence directories, excluding symlinks). Edges are `{from,to,waypoints,tracks}`: intermediate row integers and one zero-based track per gutter starting at the source layer. Null means straight with no bend bundle. Straight arrivals share a track number when their bundle bends. The window supplies pixels and arrowheads. Use `docket_core::graph::build(&repo, selected, live)` with a cached `live_tickets()` snapshot; pass None on error, not an empty set. No prototype questions or multi-repo wrapper.

## Acceptance evidence

- Core `routed_dags` property checks longest paths, distinct cards, hop counts, empty intermediate slots, one chain per source, shared incoming tracks and distinct bundles. `sweep_uncrosses_independent_paths` checks row optimization. Saw failures before implementing bends and sweeps. Real graph checks also verified gutter order against the JS rule.
- Rust CLI fixtures with git but no hc on PATH passed graph, show, tree, ls and ready; `PATH=/usr/bin target/release/docket --version` printed `docket 0.1.0`. Fake hc covered live/finished labels, nonzero, malformed JSON/state and a five-second stall. One 250 ms budget covers ls plus gets. Real `docket graph --json docket-dnc` showed .3/.4/.5 building. Did not stop Herdr. Only verbs present on this branch verified.
- Compared release JSON against the identical `../docket/mod/graph.py` (main checkout has its required questions.json) on both real repos, live and with hc absent. All epic and node IDs, layers, statuses, blockers, docs, unlock counts and ordered edge endpoints matched. No card collisions. Dotfiles: 4 epics, 68 nodes, 57 edges; states matched (64 closed, 4 ready). Four rows and two waypoint lists differ: keeping the best sweep instead of the last reduced dot-ttt hop inversions from 1 to 0, other epic counts unchanged. Skills: 3 epics, 20 nodes, 19 edges; identical rows and waypoints. Without hc all states matched (18 closed, 1 ready, 1 building). Live only `sk-9ro.3` changed from prototype building to ready as required: `hc ls --label ticket=sk-9ro.3 --json` returned no terminals. Single live release runs including JSON parsing: dotfiles 6.9 ms, skills 5.8 ms; not a benchmark.

## Review against base

- Standards: no critical or important issues. Minor: moved property body out of macro for rustfmt. Layer boundaries, locked output and lint floor intact.
- Spec: fixed missing evidence directory in `graph.rs` after real sk-fol.1 mismatch. Added failing fixture then verified parity. No open findings.
- Risk: fixed malformed terminal states being treated as a valid empty snapshot in `graph/herdr.rs`; regression failed ready vs building before fix. Typed CLI deserialization and real graph comparison verified shape and routing. A failed get discards the entire snapshot, intentionally falling back consistently. A very large terminal list can exhaust that same budget. No open critical or important findings.

No remaining ticket work known. Window rendering, actual service shutdown and parallel branches not tested; out of scope. Coordinator owns merge and closure.

## Final `scripts/gate.sh` output (exit 0, condensed)

```text
fmt and clippy passed; no warnings
CLI graph 3 passed; read 2 passed; version 1 passed
core graph 2 passed; codec 6 passed; 0 failed
remaining unit/doc targets 0 failed
advisories ok, bans ok, licenses ok, sources ok
lint floor ok (68 entries, 3 crates)
text guard ok (14 tests, 0 expectations)
.........
Ran 9 tests in 0.240s
OK
```
