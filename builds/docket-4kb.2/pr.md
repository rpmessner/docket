## Summary

Tickets: docket-4kb.2

Design: docket-4kb.2 docket-q-1411c7874eb4069a 37e5cdd30477cee4c3433823add2c2111e9abd1c1cb872dbfa8b08c58a0474d3 Tab row

Visual change: docket-4kb.2/toggle-shown: wide window with Decisions shown: a sidebar icon button at the right end of the ticket side's tab row, where "Focus tickets" was.

Visual change: docket-4kb.2/toggle-hidden: wide window with Decisions hidden: the icon reversed, with the number waiting on you as a badge beside it.

The button that hides the Decisions side is an icon, your pick "Tab row". You said: "the focus tickets button should be more like an icon that hides the sidebar".

```diff
 ticket side, right end of the tab row (wide window)
-  a text button: "Focus tickets" / "Show decisions N"
+  a sidebar icon button; tooltip "Hide decisions" / "Show decisions"
+  when hidden, the icon reverses and the waiting count sits beside it as a badge (none at zero, "9+" above nine)
```

It does what the text button did. No keyboard shortcut is added, because there was none; Enter or Space works when it is focused. The narrow window has no split and so no toggle, as before.

## Try it

After this is installed, in the wide window: click the icon at the right end of the Board / List / Graph tab row. Decisions hides and the count stays beside the icon. Click again to bring it back.

## Evidence

Captured: 758421511cfea3d3dd696118acd99117c276d9b7 ae0898a0fd68649fd4986b7a24a13f03a23b4ea6

Offscreen renders of the whole wide window with made-up tickets and four decisions waiting.

| Change | Before | After |
| --- | --- | --- |
| docket-4kb.2/toggle-shown | ![before](https://github.com/rpmessner/docket/blob/e93942d2337a0ccb5a00a37851d3e5c67d8175dd/docket-4kb.2/toggle-shown/built-before.png?raw=true) | ![after](https://github.com/rpmessner/docket/blob/e93942d2337a0ccb5a00a37851d3e5c67d8175dd/docket-4kb.2/toggle-shown/built-after.png?raw=true) |
| docket-4kb.2/toggle-hidden | ![before](https://github.com/rpmessner/docket/blob/e93942d2337a0ccb5a00a37851d3e5c67d8175dd/docket-4kb.2/toggle-hidden/built-before.png?raw=true) | ![after](https://github.com/rpmessner/docket/blob/e93942d2337a0ccb5a00a37851d3e5c67d8175dd/docket-4kb.2/toggle-hidden/built-after.png?raw=true) |

- The after pictures match the pictures you picked exactly, apart from the made-up question numbers.
- Tests: the icon fires the same event as the old button, both ways, by mouse, Enter and Space; the tooltip and name change with the state; the badge equals the Decisions tab's count, disappears at zero and caps at 9+; `docket ui send focus` still works; no toggle below the split width.
- `scripts/gate.sh` exited 0 (511 window tests).

**Different from the picture you picked:** nothing visible.

**Not verified:** not tried in your real window.

## Merge Danger

**Door:** two-way

**Blast Radius:** small

One control. The kit's icon button gains an optional larger icon and badge; existing buttons render the same bounds as before, by test.

🤖 Generated with [Claude Code](https://claude.com/claude-code)
