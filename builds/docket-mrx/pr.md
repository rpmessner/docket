## Summary

Tickets: docket-mrx
Design: docket-mrx docket-q-5c879ce69e6dc946 a3f5e2c0f359965e44f639a7c5ae8113fc1a73728e417d08b68737d2ee8aa142 Direct
Visual change: docket-mrx/both-live-1198-dark: the footer names both actions: "Focus repo coordinator + chat" first, then "Focus <initiative> coordinator"
Visual change: docket-mrx/both-absent-1198-dark: with neither running, both buttons start their own coordinator by name
Visual change: docket-mrx/repo-absent-658-light: at 658 the repo and initiative buttons condense to fit beside the status
Visual change: docket-mrx/initiative-absent-658-light: at 658 the stalled chip no longer covers Start; the footer condenses first and wraps only when it can't fit
Visual change: docket-mrx/repo-only-658-light: a standalone ticket shows only the repo button

The Local footer's coordinator buttons say what they do. The repo coordinator and chat button always comes first. When the selected ticket or epic belongs to an initiative, a second button names that initiative's coordinator. Before, the only Focus button on a selected initiative went to the initiative's coordinator, and at 658 the stalled chip covered Start.

```diff
 Local footer
-  [Focus]  (scoped to the selection's initiative when there is one)
+  [Focus repo coordinator + chat]        always; --pair --focus
+  [Focus|Start <initiative> coordinator] only when the selection has an initiative; --scope
+  pressing one shows progress on that button only ("Focusing repo coordinator + chat…")
 layout: condense first, wrap only if it still doesn't fit; nothing overlaps
```

The two buttons keep their existing route checks and launch paths.

## Try it

After installing, open Local and select a ticket in an initiative. The left button names the repo coordinator and chat, and the next one names the initiative. Select a standalone ticket: only the left button remains.

## Evidence

Captured: 679b574191c8939b34a607dca786712578865c73 ebddbda47492ab15fe505a221eebeb67cf171fcb

Captured in a private headless Sway with a made-up "Atlas" project, a fake Herdr and a fake launcher, at 1198 dark and 658 light.

- **Before:**
  - the only Focus on a selected initiative went to the initiative's coordinator;
  - at 658 the stalled chip covered Start;
  - the five footer cases and the long-title test failed.
- **After:**
  - Those pass, and the gate passed at the head.
  - Real pointer clicks in the native window recorded `--pair --focus --expect t4` for the repo button and `--scope atlas-01 --focus --expect t3` for the initiative, so pressing one never invokes the other.
- **Differs from the picked pictures:**
  - At 658 with no initiative coordinator running, the footer fits on one row; the mockup forced a wrap. The long-title extra shows the wrap, with both labels intact.
  - The repo-only footer at 658 keeps "Limit reached", because there's room.
- **Not verified:** live desktop focus, and screen-reader output.

## Merge Danger

**Door:** two-way

**Blast Radius:** local-footer

The footer has one more button when an initiative is selected. Launcher protocol, stored data and remote controls are unchanged.

🤖 Generated with [Claude Code](https://claude.com/claude-code)
