## Summary

Tickets: docket-4kb.25

In the wide window, Tab now reaches a Timeline row's three actions (Still wanted, Move to Backlog, Close as stale). They already worked with the pointer and in the narrow window.

**Cause.** The divider's set-up gives the window a fallback keyboard focus before the Timeline sets up its own. Only the narrow layout took over from that fallback, so the wide Timeline had no focus of its own and Tab went to "Hide decisions" instead. A second case turned up in testing: coming from Graph, the Graph's focus survived the switch.

```diff
 crates/docket-window/src/timeline/triage.rs
-  the Timeline takes keyboard focus on entry only in the narrow layout
+  it takes focus on entry at both widths, and gives it up when another tab is shown
   later draws leave whatever control you focused alone
```

Nothing changes in how the window looks, in the row actions or in the divider.

## Try it

After this is installed: in a wide window, click Timeline and press Tab. The first row shows its three actions with Still wanted focused. Tab moves through Move to Backlog, Close as stale, Copy number, then the next row. Same after coming from Graph. F6 then Left still moves the divider. You do not need to press Enter on any action.

## Evidence


Captured: 8533c851024786a8c970c81e136193712d4df854 934572e7e45816e50859bc6a9e15738f6f06385d

No pictures: keyboard focus only.

- **Before**, the new tests on the unfixed code: opening the Timeline first at 1198, and switching to it from another tab, both failed with "missing Tooltip Still wanted" (focus was on Hide decisions). **After:** pass.
- The tests cover 1198 and 658; Tab through all four controls on two rows; arriving from List, Graph and Backlog; resizing from 658 to 1198; F6 then Left moving the divider 10 px.
- Board, List, Graph and Backlog opened fresh at 1198 were probed for the same fault: each moved focus on every Tab. No change needed there.
- `scripts/gate.sh` exited 0 (568 window tests), including the row size test from pull request 251.

**Not verified:** not tried in your real window.

## Merge Danger

**Door:** two-way

**Blast Radius:** small

Where keyboard focus starts on the Timeline. If wrong, Tab would start somewhere unexpected on that tab; the pointer is unaffected.

🤖 Generated with [Claude Code](https://claude.com/claude-code)
