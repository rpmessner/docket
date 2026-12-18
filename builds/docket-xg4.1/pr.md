## Summary

Tickets: docket-xg4.1
Design: docket-xg4.1 docket-q-98240eae5a86b93f 90653c7586e6f0ed74056a34569b46c26e079292e49254c873d8cd9e631ced06 Hide labels when zoomed out
Visual change: docket-xg4.1/fitted-graph: every node leads with its ID; "in review" and the approval label are hidden on nodes narrower than about 74% zoom.

Graph nodes always lead with their ticket ID. Before, a node approved through its epic showed "Approved vi..." where the ID should be.

```diff
 node top row
-  [ID: flex_1, starts at 0 width] [approval label: full width]
+  [ID: own width]
+  card_secondary()            # gets only the space left over
+    "in review" · approval label · "unblocks N"
+    hidden on cards narrower than 155px (about 74% zoom)
```

The owner picked hiding the labels on small nodes, "Hide labels when zoomed out" (docket-q-98240eae5a86b93f). At 100% they still show after the ID, and a node in review keeps its accent border.

## Try it

Open Graph on an epic whose children were approved through the epic, at the fitted zoom: every node shows its ticket ID. Zoom to 100%: "Approved via …" shows after the ID.

## Evidence

Captured: 6424850ba2a0b2bfa6d5fd8642c4fd55a492d6a7 0d337347cd5f63356c64592dfe018f0e40ebb6d7

Pictures: made-up data, 658 wide, fitted (33%).

Tests in `input_tests/graph_input.rs`:
- `graph_nodes_always_show_ticket_id_when_zoomed_out`, at 658 and 1198, fitted and at 100%. At base it fails with "harbour-ep1.4 id box was crushed to 0px inside card 67px"; at the head it passes.
- `cargo test -p docket-window graph_`: 27 passed. Full gate passed at 86c6b52f.

## Merge Danger

**Door:** two-way

**Blast Radius:** Graph nodes only. Labels on small nodes are hidden; at 100% they still show.

🤖 Generated with [Claude Code](https://claude.com/claude-code)
