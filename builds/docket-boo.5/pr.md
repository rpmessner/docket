## Summary

Home, your pick A: Stuck across the top, then four equal card lanes for every project together. It opens by command for now, and the Board stays the first tab.

```text
Home  (docket ui send home)
  Stuck                                  hidden when empty
  ┌ Building ┐ ┌ Finishing up ┐ ┌ On deck ┐ ┌ Blocked ┐
  │ 5 cards  │ │ 5 cards      │ │ Starting │ │ by cause │
  │ Show N › │ │ Show N ›     │ │ places   │ │ yours 1st│
  └──────────┘ └──────────────┘ └──────────┘ └──────────┘
  1130 px: Blocked moves under On deck · 700 px: lanes stack
```

- Home places every card through the same ticket-state decision as List, Graph, the reader and the footer (#664), so their counts always agree. The footer now counts the current scope: in All projects it counts every project, not just the last one selected.
- While Home is open, no ticket-view tab is selected. `docket ui send board` brings back the Board with its tab highlighted.
- A terminal button shows only on cards whose build is live, and refuses if the terminal has gone.

Tickets: docket-boo.5
Design: docket-boo.5 docket-q-f2b8fac5d6099e2b e7dea08ddadf787d31cb975511cdaf93d086cd5fffea93cd003dcd3d7ae34a7a A: four equal lanes with ticket cards
Visual change: docket-boo.5/lane-order: all projects in the same lanes, Stuck lifted above them, five cards per busy lane before Show N more
Visual change: docket-boo.5/card-detail: whole ticket numbers, known facts, a terminal button only on live rows, no repeated project label in one project
Visual change: docket-boo.5/start-order: Starting first, then machine-wide places kept as numbered; the approval link when places aren't known
Visual change: docket-boo.5/blocked-causes: Blocked grouped by cause, your decisions first, affected tickets under the count
Visual change: docket-boo.5/responsive-lanes: Blocked under On deck at 1130 px, lanes stacked at 700 px
Visual change: docket-boo.5/empty-lanes: Stuck hidden when empty; On deck says why it's empty and links to approvals

## Try it

Rebuild and relaunch the window, choose All projects and run `docket ui send home`. Open a Show N more and a Blocked count. Pick one project: its cards keep their machine-wide places without repeating the project name. Run `docket ui send board` to go back.

## Evidence

Captured: fb81d22e720e8006978cd12a60c71b6ca6e37bd4 908afbb5571bcbe563fab39505303f888f6d91c1

The before side is today's Board, since Home is new. All pictures come from regular builds of both commits in a private Sway session with three made-up projects, the same window sizes and the same isolated endpoints.

| Change | Before | After |
| --- | --- | --- |
| docket-boo.5/lane-order | ![before](https://github.com/rpmessner/docket/blob/51dc1d07a7c9974803cf5788add68e50df3b78b9/docket-boo.5/lane-order/build-before.png?raw=true) | ![after](https://github.com/rpmessner/docket/blob/51dc1d07a7c9974803cf5788add68e50df3b78b9/docket-boo.5/lane-order/build-after.png?raw=true) |
| docket-boo.5/card-detail | ![before](https://github.com/rpmessner/docket/blob/51dc1d07a7c9974803cf5788add68e50df3b78b9/docket-boo.5/card-detail/build-before.png?raw=true) | ![after](https://github.com/rpmessner/docket/blob/51dc1d07a7c9974803cf5788add68e50df3b78b9/docket-boo.5/card-detail/build-after.png?raw=true) |
| docket-boo.5/start-order | ![before](https://github.com/rpmessner/docket/blob/51dc1d07a7c9974803cf5788add68e50df3b78b9/docket-boo.5/start-order/build-before.png?raw=true) | ![after](https://github.com/rpmessner/docket/blob/51dc1d07a7c9974803cf5788add68e50df3b78b9/docket-boo.5/start-order/build-after.png?raw=true) |
| docket-boo.5/blocked-causes | ![before](https://github.com/rpmessner/docket/blob/51dc1d07a7c9974803cf5788add68e50df3b78b9/docket-boo.5/blocked-causes/build-before.png?raw=true) | ![after](https://github.com/rpmessner/docket/blob/51dc1d07a7c9974803cf5788add68e50df3b78b9/docket-boo.5/blocked-causes/build-after.png?raw=true) |
| docket-boo.5/responsive-lanes | ![before](https://github.com/rpmessner/docket/blob/51dc1d07a7c9974803cf5788add68e50df3b78b9/docket-boo.5/responsive-lanes/build-before.png?raw=true) | ![after](https://github.com/rpmessner/docket/blob/51dc1d07a7c9974803cf5788add68e50df3b78b9/docket-boo.5/responsive-lanes/build-after.png?raw=true) |
| docket-boo.5/empty-lanes | ![before](https://github.com/rpmessner/docket/blob/51dc1d07a7c9974803cf5788add68e50df3b78b9/docket-boo.5/empty-lanes/build-before.png?raw=true) | ![after](https://github.com/rpmessner/docket/blob/51dc1d07a7c9974803cf5788add68e50df3b78b9/docket-boo.5/empty-lanes/build-after.png?raw=true) |

The first-read, no-tickets and warning states use the same messages and placement as the picked design: ![before](https://github.com/rpmessner/docket/blob/51dc1d07a7c9974803cf5788add68e50df3b78b9/docket-boo.5/read-states/build-before.png?raw=true) ![after](https://github.com/rpmessner/docket/blob/51dc1d07a7c9974803cf5788add68e50df3b78b9/docket-boo.5/read-states/build-after.png?raw=true)

- In the private session, each question, step and pull request opened in Decisions, and Copy number copied the ticket number. With Herdr and GitHub stubs offline, Home kept their last reads, and Try again recovered both.
- A rendered-frame test failed with "Home highlights Board" and passes now. A simulated-input test covers a Board/Home focus loop that the first check run found.
- `nice -n 19 env CARGO_BUILD_JOBS=3 RUST_TEST_THREADS=3 scripts/gate.sh` exited 0 on the final merged commit.
- After merging main, Home's flat buttons and scrollable pane moved onto the shared control kit that #661 requires, with no change to their look or keys.
- Not done: the offscreen `docket ui shot` still captures Board rather than Home.

## Merge Danger

**Door:** two-way

**Blast Radius:** window

Home is a new page reached by command; the Board and other tabs are unchanged. Other window builds (status column, Do first) may conflict in shared view code.

🤖 Generated with [Claude Code](https://claude.com/claude-code)
