# Finding work across 20 epics in Split desk

**Try [A, Stack](../builds/docket-dnc.37.6/evidence/concept-a.html) first.** All six epics that need attention fit above the fold. Open Offline maps, then switch between Graph and Board. Compare how much room the same tickets get in [B, Index](../builds/docket-dnc.37.6/evidence/concept-b.html). Try [C, Map](../builds/docket-dnc.37.6/evidence/concept-c.html) if you want to compare progress across the whole project before choosing an epic.

Open the local files in the main checkout. Reload resets the sample. The decision pane is a width constraint, not a live inbox. No marks leave the page.

## What breaks first

Graph loses the other end of a dependency before it runs out of room. Board runs out of height. Neither needs a canvas of 300 tickets.

Harbor has 300 child tickets across 20 epics of 10 to 22 tickets each. Six epics finished, eight are idle, four have a build, and two need work from each other. The sample has 152 done, 118 blocked, four building and 26 ready. Six ready tickets have go. Idle means no build or external blocker in this sample, not no ready work. In fact **13 of the 20 unmarked ready tickets are in Idle**. Timeline already sorts open tickets by longest idle time. Keep that separate from epic activity.

At `98bb7a8`, applying today's layout to those records gives this picture:

- Graph opens Travel notes, an idle epic with 15 internal edges. `docket-core/src/graph.rs` sorts open epics before closed, then by descending edge count and creation date. Only sibling links enter the layout. Fare estimates needs Transfer alerts and vice versa, but neither link gets drawn. Two different ready roots feed two blocked chains, not a ticket cycle. Drawing all 118 arrows together would add crossings without answering which root to mark.
- `docket-window/src/graph.rs` shows one diagram, a position and wraparound arrows. Changing epic resets the camera. A 210 × 46 node fits fewer than four columns at native size in the 800 px content area of a 1280 px Split desk. A six-node chain needs at least 1260 px before gutters. Keep drag, zoom and node selection. Don't make zooming out the only way to find another epic.
- Board has 14 open rows. Every row has blocked work, so Blocked only still leaves 14. With two 19 px lines and roughly 16 px padding per card, the blocked column alone takes about 7,200 px including 8 px gaps, before headings. `board.rs` gives each row a segmented bar and a Graph jump. It shows go on cards. Show Done and the clickable overflow help on open rows, but `graph/dashboard.rs` turns the six finished rows into one horizontal text summary.
- Marking all 20 individually costs at least 40 activations for selection and Mark go, plus finding and switching. In the first 1,958 records of `events.jsonl` on Dec 13, 12 of 13 Go clicks came from GraphReading, all 12 in one process. There were 48 Graph toggles (37 click, 11 window), 14 Next/Previous clicks, 75 zoom records and 26 drag ends. Five zoom records reached 25%. These are event counts, not independent tasks or proof of intent. The sample extends the earlier [workflow note](2026-12-13-research-navigation-workflows.md). It cannot tell us how often someone would authorize a whole project.

## Walk the same jobs

Count control activations from a fresh Graph, excluding reading, scrolling and camera movement. The prototypes also offer these routes directly on Board. Today's examples assume creation order follows the fixture and finished parents are closed. They are walkthroughs, not timings.

| Job | Today | A · Stack | B · Index | C · Map |
|---|---|---|---|---|
| Find all 20 ready without go | Switch to Board, scan 14 rows and compare ready markers by hand. On Graph, at least 13 epic changes to inspect all open diagrams | 1 | 1 | 1 |
| Identify both cross-epic pairs by ID | Board then Blocked only, 2 plus scan 118 cards. Open both cards if the compact label hides IDs, 4 total | 1 | 1 | 1 |
| Review all 15 Quick export titles | 4 Previous jumps from 1 to 17 if you know the position, then fit or pan. No direct finished Board row | 2 | 2 via filter, 1 with rail scroll | 2 via filter, 1 with map scroll |
| See Offline maps nodes | 6 Next jumps in fixture order | 1 | 0 | 1 |
| Switch between unrelated open epics | 1 to 10 arrow clicks if positions known | 1 plus possible scroll | 1 plus possible rail scroll | 2 via map |

1. **Harbor · Ready · 20 unmarked** lists names under epics, including folded work. Pick a ticket for Mark go or Open epic. This shortcut always names the project, independent of the state filter.
2. **2 cross-epic links** shows `har-179` waiting for `har-193` (go) and `har-194` waiting for `har-178` (no go). Open Fare estimates instead to trace the dependent chain. Open neighbour moves to Transfer alerts. A go mark does not mean the blocker has closed.
3. **Finished → Quick export** lists `har-367` through `har-353`, newest first. A expands in place, B keeps the index, C replaces the map. For a partial epic, open it and choose Done.

The upper Mark N go applies to the **named scope**, including folded rows. Active, Idle and other filters change it. Opening a detail does not. The second action sits inside the epic header. The law of common region informed that separation: the upper action shares a bounded strip with its own counts. Try Mark 20 go → Confirm → Undo, then Offline maps → Mark 2 go. Only ready and unmarked tickets qualify. A single match skips confirmation. This models docket-dnc.37.7 placement, not its final policy. Production should recheck membership before applying, exclude inherited go and show the scope again on confirmation. Undo reverses marks, not started builds.

## A. Expand one row in the stack

[Graph](../builds/docket-dnc.37.6/evidence/concept-a-graph.png) · [Board](../builds/docket-dnc.37.6/evidence/concept-a-board.png) · [Open chain](../builds/docket-dnc.37.6/evidence/concept-a-focus.png)

Keep Board's progress bars. Put Active and Cross-blocked first. Fold Idle and Finished into two totals. The same row opens a full-width diagram or Board lanes. Switching views keeps the epic. Opening a second row displaces the first, so comparing distant work costs a scroll.

Rendered density review: **minor disclosure issue**. The Idle button shows 14 ready and 1 go but leaves the most important subtraction to the reader. Add "13 unmarked" on that line. **Minor scanning issue** on Board: wrapping go below ready weakens comparison. Give go its own 48 px column. Load and priority pass: six aligned summaries and both folds fit without scrolling, including at 1024 × 768.

Usable slices: (1) fold idle rows with totals and make finished names open scoped List. (2) Offer the same jump list above Graph with selection and camera restoration. (3) Add cross-epic blocker jumps and the scoped ready queue beside bulk marking. Freeze row order while a drawer is open so a reload cannot move the next target.

## B. Keep an epic index beside the work

[Graph](../builds/docket-dnc.37.6/evidence/concept-b-graph.png) · [Board](../builds/docket-dnc.37.6/evidence/concept-b-board.png) · [Narrow](../builds/docket-dnc.37.6/evidence/concept-b-narrow.png)

A 214 px rail lists epics by state with ready and go totals. The first active diagram opens immediately. Choosing another epic replaces the work without pushing the index down. This is the fastest option for alternating between known epics, but the rail adds a third scroll region beside Decisions.

Rendered density review: **major disclosure issue**. At 1024 px even the reduced 174 px rail clips the third Offline maps node column. Below 760 px of ticket content, replace the rail with an Epic picker that closes on selection. **Minor scanning issue**: the rail lists ready and go but no blocked count. Add the count beside each cross-blocked name. Priority and load pass at 1280 px: all six priority names and the selected diagram are visible together.

Usable slices: (1) ship a searchable epic picker with counts and direct Graph jumps. (2) Pin it at wide widths and share selection with Board. (3) Restore each epic's camera and rail offset on return, including after a neighbour jump.

## C. Zoom out to epic tiles, then focus

[Graph](../builds/docket-dnc.37.6/evidence/concept-c-graph.png) · [Board](../builds/docket-dnc.37.6/evidence/concept-c-board.png) · [Focus](../builds/docket-dnc.37.6/evidence/concept-c-focus.png)

Graph tiles summarize progress instead of shrinking text. Board tiles show lane counts. The two linked epics sit side by side and name each other. Choose a tile for full-width detail with its outside blocker above the local chain. Epic map returns to the overview. The overview disappears during inspection.

Rendered density review: **minor scanning and load issues**. Four columns repeat labels and make exact comparisons slower than A. Keep name, ready and go; move done fractions into the progress label. **Minor disclosure issue**: the Graph map needs 755 px in a 571 px viewport. Compress finished tiles to a single name and total. Priority passes: both sides of the dependency remain above the fold. Pairing tiles will break down when an epic has several neighbours. Show the first unresolved link and a count leading to the full list instead of duplicating tiles.

Usable slices: (1) add a Graph overview with state filters and direct focus. (2) Add blocker links with return to the same tile and filter. (3) Offer Board lane summaries on the same map.

## Recommendation and limits

Choose A and borrow C's explicit "Needs Transfer alerts" label. B wins if frequent side-by-side index use is worth the narrower graph. The equal shortcut counts do not settle that choice. Try switching from Offline maps to Fare estimates and back at 1024 px before deciding.

Only active dots breathe in the overview. Inside Graph the waiting go label breathes over 3.6 seconds and running arrows fade over 5 seconds, following `graph/motion.rs`. Reduced motion leaves static labels. The mock-ups use simple chains, buttons for zoom and drag to pan. They do not reproduce native edge routing, drawer selection fading, reloads, delivery or persistence. Test real fan-in and long titles before setting width thresholds.

Headless Chromium opened all three files at 1280 × 850 and 1024 × 768. Checks covered 300 tickets, the 20-name queue, both links, 15 finished titles, project and epic batches, filtered counts and Undo. [Captures](../builds/docket-dnc.37.6/evidence/) also include ticket, ready, links, done, confirmation and light states. These local artifacts are outside the committed note.
