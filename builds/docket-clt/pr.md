## Summary

Tickets: docket-clt

In the Graph view the arrows now stay in the category of the epic you are looking at. You asked: "we shouldn't show closed epics when i'm viewing an active one when I hit the arrow."

```diff
 Graph view, an epic open: ← and → (buttons and keys)
-  walk every epic; from the last Active one, → lands on a Finished epic
+  walk only the current category (Active, Blocked by another project, Idle, Finished), in map order
+  at the first or last epic of the category the arrow dims and does nothing
 the epic map, the overall counter, Back and Forward     unchanged
```

An epic that finishes while you have it open stays on screen; the arrows then walk Finished.

## Try it

After this is installed: open an Active epic from the map in Graph and press → until it stops. You only see Active epics and the arrow dims at the end. Pick a Finished epic from the map and repeat.

## Evidence

- **Before:** in the model, Next from the first Active epic went to the next epic of any category; in the rendered test, Previous on the first Active epic wrapped to a Finished one.
  **After:** the model walks each of the four categories both ways and refuses at the ends; rendered tests at 658 and 1198 cover buttons and keys, a hidden category, a category with one epic, All projects, and an epic finishing on reload.
- `scripts/gate.sh` exits 0 at this head.

**Not verified:** not tried in a real window by hand; that is the Try it above.

## Merge Danger

**Door:** two-way

**Blast Radius:** small

Graph Previous and Next only.

🤖 Generated with [Claude Code](https://claude.com/claude-code)
