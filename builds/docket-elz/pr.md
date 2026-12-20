## Summary

Tickets: docket-elz
Design: docket-elz docket-q-b92e70578ea45c40 f4171d17c5fd2ab5eefc2f92aa3adfd15c597ae213434465b05fe8dcc6d541af Inline stage
Visual change: docket-elz/graph-stages: a building ticket's node shows its factory stage (Review, Correct, Try it) in place of Building, with Off graph beside it when its last move was off the factory's graph
Visual change: docket-elz/epic-map: the epic map's building count becomes one breakdown by stage, with the off-graph subset after a divider

```text
window background snapshot
  for each building ticket: read builds/<ticket>/loop.md (the existing loop parser)
    latest stage -> node label (Review / Correct / Try it ...)
    last move off-graph -> "· Off graph"
    no stage log -> "Building", as today
  build folders are watched, so a logged move redraws the node without a restart
```

How stages are recorded, Board, List, Timeline and the factory view are unchanged.

## Evidence

Captured: 1b77418e4fa020dde62be9b24967378f99176d11 349f7814b0bd1a06b96daa98057b58044ceb4ca8

- A live window (made-up Harbor project in headless sway) showed Review, then Try it after only the synthetic `loop.md` changed, in the same process.
- **Before:** `input_tests::graph_stages` failed for the missing Review, Off graph, Building and map labels in turn.
  **After:** 4/4 pass, including a real file-watcher wake and the stage and off-graph counts in both the single-project and All projects views.
- Gate `nice -n 19 env CARGO_BUILD_JOBS=3 RUST_TEST_THREADS=3 scripts/gate.sh` exit 0 at 349f7814 on base 1b77418e. After the merge the generic Building label no longer repeats the stage the card already shows inline; the status test now finds Building in that inline row and still checks every state and the Stalled mark in pixels.

## Merge Danger

**Door:** two-way

**Blast Radius:** graph nodes

Reads only; a missing or unreadable stage log falls back to Building.

🤖 Generated with [Claude Code](https://claude.com/claude-code)
