## Summary

Tickets: docket-4kb.3

Design: docket-4kb.3 docket-q-c169419d4a161454 96a38415aa2a6cd01fd0a6dd8887a6d83bc7f8f2d1aa955d96682255dbbf7cf4 Breadcrumb

Visual change: docket-4kb.3/graph-658: narrow Graph: "Epic map" link, the epic's name, coloured count chips, arrows around a "2 of 6" menu, and zoom icon buttons, on one line.

Visual change: docket-4kb.3/graph-1198: the same in the wide split.

The Graph's control row is your pick, "Breadcrumb". You said: "the graph could use a redesign for the controls at the top".

```diff
 Graph, inside an epic
-  "Epic map" button, arrows, "Epic 2/6", the name, text counts, "Reset view"
+  "Epic map" as a link, then the epic's name, like a path
+  Building, Ready and Blocked counts as coloured chips with icons
+  arrows around "2 of 6", which opens a menu of the epics: number, name, counts, the current one checked
+  zoom out, fit with the percentage (resets the view), zoom in: icon buttons with tooltips
```

The jump menu was drawn closed in the mockup and is built for real here: it lists the same epics the arrows walk, and works from the keyboard (open, arrows, Enter, Escape returns to the button). The zoom buttons are new; they use the same steps and limits as the wheel.

## Try it

After this is installed: Tickets → Graph, open an epic. Click "2 of 6" and choose another epic. Use the zoom icons; click the percentage to reset.

## Evidence

Captured: 2fd6f308348f421de606d9f0131b70f93299d91e 5efb7a1089122ccc3d58a8a18ab8b2fc8e515516

Offscreen renders of the whole window inside the second of six made-up epics, with a long epic name.

| Change | Before | After |
| --- | --- | --- |
| docket-4kb.3/graph-658 | ![before](https://github.com/rpmessner/docket/blob/92344ce360eb8ba6e544456ec8f10d888be3dd1d/docket-4kb.3/graph-658/built-before.png?raw=true) | ![after](https://github.com/rpmessner/docket/blob/92344ce360eb8ba6e544456ec8f10d888be3dd1d/docket-4kb.3/graph-658/built-after.png?raw=true) |
| docket-4kb.3/graph-1198 | ![before](https://github.com/rpmessner/docket/blob/92344ce360eb8ba6e544456ec8f10d888be3dd1d/docket-4kb.3/graph-1198/built-before.png?raw=true) | ![after](https://github.com/rpmessner/docket/blob/92344ce360eb8ba6e544456ec8f10d888be3dd1d/docket-4kb.3/graph-1198/built-after.png?raw=true) |

- Tests: choosing a menu entry lands on that epic; the counter, arrows and menu always agree; with one epic the arrows are disabled and the menu says so; zoom buttons give the wheel's result and disable at the limits; a 160-character epic name ends in an ellipsis on one line at 658, with the full name in its tooltip.
- `scripts/gate.sh` exited 0 (515 window tests).

**Different from the picture you picked:** only the window's panels, merged since the mockup, which shift everything by the frame. Before that merge the control row matched the picture exactly.

**Not verified:** not tried in your real window. The menu will move to the kit's shared menu style when the right-click menus build (docket-4kb.20) lands.

## Merge Danger

**Door:** two-way

**Blast Radius:** small

The Graph's control row. The graph itself, panning, wheel zoom and the moving dots on edges are unchanged.

🤖 Generated with [Claude Code](https://claude.com/claude-code)
