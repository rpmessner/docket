## Summary

The Graph's counter now counts the epics its arrows can reach. You reported: "the epic arrows list 2/6 but we can only see 2".

```diff
 Graph, the counter beside the arrows
-  "Epic N/M": N and M from every epic's diagram, in every category
+  "Epic N/M": N and M from the category the arrows walk (Active, Cross-blocked, Idle or Finished)
 arrows, Epic map tiles, counter
-  three separate computations
+  one list (`Overview::group_items`) feeds all three
```

The arrows were right: they stay inside the focused epic's category, as decided earlier. The total was counting every category.

## Evidence

- **Before:** `graph_arrows_count_only_reachable_epics` failed: six epics (parked, cross-blocked and finished among them), forward reached two, the counter read 2/6.
  **After:** it passes: the counter reads "Epic 1/2" then "Epic 2/2", and the Epic map shows the same two tiles under Active.
- Also covered: a category of one reads "Epic 1/1"; the ends of a category; navigation after a child is finished.
- `scripts/gate.sh` exited 0 (window tests 462 passed).

Nothing to try that differs in look: wording and layout are unchanged, only the number.

**Not verified:** not tried in your real window.

## Merge Danger

**Door:** two-way

**Blast Radius:** small

The Graph's counter; the Board's epic grouping shares the list and its tests pass.

🤖 Generated with [Claude Code](https://claude.com/claude-code)
