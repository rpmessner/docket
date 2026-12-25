## Summary

In the Graph (option A, lines spread and arrivals join), you can follow each line from the ticket it leaves: lines leaving one ticket start at their own heights, and lines crossing the same row no longer sit on top of each other. Lines into one ticket still join into one arrow.

```diff
 route a line
-  every horizontal run at the row's center
-  one vertical lane per target ticket in each gap
+  its own height in each row it runs along
+  its own lane in each gap it bends in
+  lines into one ticket join on their last bend and share one arrow
+  lines out of one card stacked so they never cross on the way out
+  dashes counted from the arrowhead, so a joined dashed stretch stays dashed
```

Ticket positions, colors, dashes for closed blockers, highlighting, the moving dot, zoom, pan and Fit are unchanged.

Tickets: docket-yxv
Design: docket-yxv docket-q-0b610fb5d632ec0c 3462c00aa35c089a4c1211789d31ae469d4dfd7dc51baa4989cb59f03cc12619 A: lines spread, arrivals join (mockup)
Visual change: docket-yxv/graph-lines: lines leaving a ticket and crossing a row each get their own height and lane; arrivals into one ticket join into one arrow

## Try it

Open the Graph on the build slots epic (docket-nwi) and look at docket-nwi.11: count the lines leaving it and follow each one to its ticket. Then open a small epic such as docket-n0r: a ticket with a single line out keeps it in the middle, and a line between tickets on the same row stays straight.

## Evidence

The captures use a scratch copy of docket's own tickets with docket-nwi.11 reopened and docket-nwi.22 closed, so the busy ticket's eight lines show as open (solid) blockers. In the live tickets docket-nwi.11 is closed, so those lines are dashed. Before is a build of main, after is this branch, at the same size, theme and data.

Captured: 951833cb86e0ddf191b62247a938570a019fd1c2 d746f9008a0474e3f632ea6a09ccbd3c8217258f

Tests:
- `graph::layout::tests::routed_dags`: random graphs; lanes shared only into one ticket, no two lines share a stretch except the joined arrival, lines out of one ticket never cross on the way out, straight hops keep their height.
- `no_two_lines_share_a_stretch_in_a_dense_fan`, `lines_out_of_one_ticket_start_at_their_own_heights`, `lines_into_one_ticket_join_into_one_arrival`, `a_ticket_with_one_line_out_keeps_it_in_the_middle`, `a_line_between_tickets_on_one_row_stays_straight`, `the_same_tickets_always_lay_out_the_same`.
- `graph::tests::largest_epic_routes_miss_every_card` now also checks no shared stretch and one end point per target, at 25% to 300% zoom.

Not separately tested: below 45% zoom lines draw thinner as before, and at 25% the busiest row's lines sit under 2 px apart and read as one band.

Found in these captures and already on main: a blocked card's "blocks N" label is cut to "locks N" (docket-t9p).

## Merge Danger

**Door:** two-way

**Blast Radius:** graph

`docket graph --json` gains a `levels` field, and `tracks` now holds one lane per line (a straight hop is empty). Its readers are docket's CLI test and the window.

🤖 Generated with [Claude Code](https://claude.com/claude-code)
