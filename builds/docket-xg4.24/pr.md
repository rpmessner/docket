## Summary

Tickets: docket-xg4.24
Design: docket-xg4.24 docket-q-f098cf7f5d3faa08 30f651ea357780b7c160a4ceda92d7f210ced8a21528074f6013d18866b1aca3 Pause bars
Visual change: docket-xg4.24/list-row: List rows and the status filter use the five words, with Pause bars for Stalled.
Visual change: docket-xg4.24/board-card: the Board gets a Stalled lane and card mark; a claim with no running build leaves Ready.
Visual change: docket-xg4.24/graph-node: Graph nodes, toolbar and legend use the same five marks.
Visual change: docket-xg4.24/timeline-row: Timeline rows use the same marks; closed epics stay hidden.
Visual change: docket-xg4.24/reader-state: the ticket reader and its relation badges use the same words and marks.

One status vocabulary across local ticket views: **Blocked, Ready, Building, Stalled, Done**. A claimed ticket with nothing running is Stalled, shown with Pause bars. An epic's Children list shows each child's status as a row badge (Row badges, docket-q-3bae96bbd3ab7dc7).

```text
display_state(ticket)          one projection for List, Board, Graph, Timeline, reader
  closed                 -> Done
  live build             -> Building
  claimed, nothing runs  -> Stalled   (Pause bars)
  open dependency        -> Blocked
  otherwise              -> Ready
```

## Evidence

Made-up data (fictional Atlas tickets), dark; 1198 wide except the reader at 658.

Captured: 9d4c274f6ca2c06c0f2a86c626ce7ad56c5a7cfc c738dcc1fbb12765b8933d48cb287f644e1a096a

| Change | Before | After |
| --- | --- | --- |
| docket-xg4.24/list-row | ![before](https://github.com/rpmessner/docket/blob/4c60535238d10b7d1fe3aa7efc8f8012fc88685a/docket-xg4.24/list-row/before.png?raw=true) | ![after](https://github.com/rpmessner/docket/blob/4c60535238d10b7d1fe3aa7efc8f8012fc88685a/docket-xg4.24/list-row/after.png?raw=true) |
| docket-xg4.24/board-card | ![before](https://github.com/rpmessner/docket/blob/4c60535238d10b7d1fe3aa7efc8f8012fc88685a/docket-xg4.24/board-card/before.png?raw=true) | ![after](https://github.com/rpmessner/docket/blob/4c60535238d10b7d1fe3aa7efc8f8012fc88685a/docket-xg4.24/board-card/after.png?raw=true) |
| docket-xg4.24/graph-node | ![before](https://github.com/rpmessner/docket/blob/4c60535238d10b7d1fe3aa7efc8f8012fc88685a/docket-xg4.24/graph-node/before.png?raw=true) | ![after](https://github.com/rpmessner/docket/blob/4c60535238d10b7d1fe3aa7efc8f8012fc88685a/docket-xg4.24/graph-node/after.png?raw=true) |
| docket-xg4.24/timeline-row | ![before](https://github.com/rpmessner/docket/blob/4c60535238d10b7d1fe3aa7efc8f8012fc88685a/docket-xg4.24/timeline-row/before.png?raw=true) | ![after](https://github.com/rpmessner/docket/blob/4c60535238d10b7d1fe3aa7efc8f8012fc88685a/docket-xg4.24/timeline-row/after.png?raw=true) |
| docket-xg4.24/reader-state | ![before](https://github.com/rpmessner/docket/blob/4c60535238d10b7d1fe3aa7efc8f8012fc88685a/docket-xg4.24/reader-state/before.png?raw=true) | ![after](https://github.com/rpmessner/docket/blob/4c60535238d10b7d1fe3aa7efc8f8012fc88685a/docket-xg4.24/reader-state/after.png?raw=true) |

Row badges on an epic's Children list (658), before and after:

![before](https://github.com/rpmessner/docket/blob/4c60535238d10b7d1fe3aa7efc8f8012fc88685a/docket-xg4.24/reader-children/before.png?raw=true) ![after](https://github.com/rpmessner/docket/blob/4c60535238d10b7d1fe3aa7efc8f8012fc88685a/docket-xg4.24/reader-children/after.png?raw=true)

- **Before:** the graph mark test saw no pause bars; List, Board, Graph and Timeline showed a claim with nothing running as Ready.
  **After:** rendered tests check all five words, the pause pixels, the List filter order, Board lanes, Graph toolbar and legend, Timeline and the Children badges. Stalled ink contrast is 6.12:1 on List and reader fills and 8.54:1 on Graph cards.
- Two regressions caught in review and fixed with tests: long Board IDs no longer truncate at narrow widths, and the Timeline keeps closed epics hidden.
- Gate `nice -n 19 env CARGO_BUILD_JOBS=3 RUST_TEST_THREADS=3 scripts/gate.sh` exit 0 at c0977abc on base 3dc6286f; c738dcc1 is a clean merge of 9d4c274f with focused tests passing.
- **Not in this PR** (moved to docket-xg4.37's design round, not pictured yet): Mergeable in the All projects PR bar, epic progress and conditional Blocked, epic metadata words, footer stalled-count parity, Machines/far views, and where a slot wait sits on the Board.

## Merge Danger

**Door:** two-way

**Blast Radius:** window

Display only. No ticket file, wire format or stored status changes; the CLI and remote callers keep their states.

🤖 Generated with [Claude Code](https://claude.com/claude-code)
