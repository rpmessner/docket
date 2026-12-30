## Summary

One reading of a ticket's state, used by List, Graph, the ticket reader, the Board lanes and the footer, so they always say the same thing. Your pick B: List shows state and reason in their own aligned columns.

```text
ticket_state(ticket) -> (state, reason)     one decision, seven states
  List      state | reason columns; narrow panes put both under the title
  Graph     same marks on nodes, legend and counts; reason on hover or focus
  Reader    Blocked · Its hold can't be read   (was "Held · state unknown")
  Board     Finishing up -> Coordinator handoff, needs approval -> Blocked
  Footer    1 stuck   (was 2 stalled: a ticket in review is Finishing up)
```

Tickets: docket-boo.4
Design: docket-boo.4 docket-q-c52a15737525bd50 3bb63eb391431369aef6ab26b42f1d47b1afc757016e95f83fc3864488f72ebb B: an aligned status column
Visual change: docket-boo.4/list-status: state and reason in aligned columns, with the same seven words and marks in the List filter
Visual change: docket-boo.4/graph-status: the same marks on nodes, legend and counts; plain labels and neutral borders; the reason on hover or focus
Visual change: docket-boo.4/ticket-status: an unreadable hold or question says Blocked with the reason, separated from the ticket details by a rule
Visual change: docket-boo.4/lane-placement: Finishing up goes to Coordinator handoff, On deck to Ready, Stuck to Stalled, and work that needs your approval to Blocked

## Try it

Rebuild and relaunch the window. In List, read across the state and reason columns, then narrow the pane until both move under the title. In Graph, hover or Tab to a node's state to see its reason. Click the stuck count in the footer: List shows only the stuck ticket, not the one finishing up.

## Evidence

Captured: 82dc6e7905de64bf6529cdf0b593860505478108 2b5ce4e39211b22c86b0d42f0aa0c029ab7c8f5c

Both sides come from regular builds in a private Sway session at 1600 × 1000, with one made-up project and the same isolated endpoints.

| Change | Before | After |
| --- | --- | --- |
| docket-boo.4/list-status | ![before](https://github.com/rpmessner/docket/blob/e346ff4f5022bb3c0a8090d5d3196051931c3805/docket-boo.4/list-status/build-before.png?raw=true) | ![after](https://github.com/rpmessner/docket/blob/e346ff4f5022bb3c0a8090d5d3196051931c3805/docket-boo.4/list-status/build-after.png?raw=true) |
| docket-boo.4/graph-status | ![before](https://github.com/rpmessner/docket/blob/e346ff4f5022bb3c0a8090d5d3196051931c3805/docket-boo.4/graph-status/build-before.png?raw=true) | ![after](https://github.com/rpmessner/docket/blob/e346ff4f5022bb3c0a8090d5d3196051931c3805/docket-boo.4/graph-status/build-after.png?raw=true) |
| docket-boo.4/ticket-status | ![before](https://github.com/rpmessner/docket/blob/e346ff4f5022bb3c0a8090d5d3196051931c3805/docket-boo.4/ticket-status/build-before.png?raw=true) | ![after](https://github.com/rpmessner/docket/blob/e346ff4f5022bb3c0a8090d5d3196051931c3805/docket-boo.4/ticket-status/build-after.png?raw=true) |
| docket-boo.4/lane-placement | ![before](https://github.com/rpmessner/docket/blob/e346ff4f5022bb3c0a8090d5d3196051931c3805/docket-boo.4/lane-placement/build-before.png?raw=true) | ![after](https://github.com/rpmessner/docket/blob/e346ff4f5022bb3c0a8090d5d3196051931c3805/docket-boo.4/lane-placement/build-after.png?raw=true) |

The footer's **1 stuck** (was **2 stalled**) shows in the list-status and lane-placement pictures above.

The narrow List fallback, in the dark theme: ![after](https://github.com/rpmessner/docket/blob/e346ff4f5022bb3c0a8090d5d3196051931c3805/docket-boo.4/extras/build-narrow-list.png?raw=true)

A Graph node's reason on hover: ![after](https://github.com/rpmessner/docket/blob/e346ff4f5022bb3c0a8090d5d3196051931c3805/docket-boo.4/extras/build-graph-reason.png?raw=true)

- `nice -n 19 env CARGO_BUILD_JOBS=3 RUST_TEST_THREADS=3 scripts/gate.sh` exited 0 on the merged commit, with all 1,270 window tests passing.
- The window and the command line agree on each state for the made-up project. They weren't compared across your real projects.

## Merge Danger

**Door:** two-way

**Blast Radius:** window

Every ticket view reads state through the new decision, so a wrong rule would show in all of them at once. The Board lanes are temporary until Home (#663) replaces them. #663 and docket-8xg.2 touch nearby window code and may need a merge.

🤖 Generated with [Claude Code](https://claude.com/claude-code)
