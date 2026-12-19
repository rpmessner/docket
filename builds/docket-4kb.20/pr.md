## Summary

Tickets: docket-4kb.20

Design: docket-4kb.20 docket-q-a159b36a5959df4b a142fb0885ecb9208c01442a52ff315aa084abd841f3f00fadfd28cf84805ba5 Kit menu

Visual change: docket-4kb.20/menu-658: narrow window with a project button's right-click menu open: a rounded panel, an icon before each item, the highlighted item in blue, the shortcut at the right.

Visual change: docket-4kb.20/menu-1198: the same in the wide split.

Every right-click menu in the window uses one kit menu style, your pick "Kit menu".

```diff
 right-click menus (project buttons, tabs, tickets, question links, steps, pull requests, selected text)
-  plain rows, 31 px, no icons
+  a rounded panel; an icon before each item; 32 px rows; the item under the pointer highlighted; shortcuts aligned right
 control kit
+  menu_panel and menu_row, for any menu in the window to share
```

What each item does and every shortcut are unchanged. A test lists every menu in the window, so a new one cannot skip the style.

## Try it

After this is installed: right-click a project button in the top bar, then a ticket on the Board, then a pull request card. All three menus look the same.

## Evidence

Captured: 2fd6f308348f421de606d9f0131b70f93299d91e 71b5eb97ddcccd07b20bf0b6b5816c8b62ce3c68

Offscreen renders of the whole window with a made-up project's menu open.

| Change | Before | After |
| --- | --- | --- |
| docket-4kb.20/menu-658 | ![before](https://github.com/rpmessner/docket/blob/fa6017857fae299acf87bfdad232ca6c00f9ebbb/docket-4kb.20/menu-658/built-before.png?raw=true) | ![after](https://github.com/rpmessner/docket/blob/fa6017857fae299acf87bfdad232ca6c00f9ebbb/docket-4kb.20/menu-658/built-after.png?raw=true) |
| docket-4kb.20/menu-1198 | ![before](https://github.com/rpmessner/docket/blob/fa6017857fae299acf87bfdad232ca6c00f9ebbb/docket-4kb.20/menu-1198/built-before.png?raw=true) | ![after](https://github.com/rpmessner/docket/blob/fa6017857fae299acf87bfdad232ca6c00f9ebbb/docket-4kb.20/menu-1198/built-after.png?raw=true) |

- Tests: every offered action in every menu has the kit row and fires once; Shift+F10, pointer, arrows, Enter and Escape work as before and focus returns; a 160-character item ends in an ellipsis before its shortcut at 300, 548, 658 and 1198; a menu near the window's edge stays inside it.
- `scripts/gate.sh` exited 0 (512 window tests).

**Different from the picture you picked:** the "Enter" hint on the highlighted row is brighter than pictured. The picture's grey measured 4.3:1 against the highlight; it is now 7.6:1. The window's panels, merged since the mockup, shift the menu by the frame.

**Not verified:** not tried in your real window.

## Merge Danger

**Door:** two-way

**Blast Radius:** small

The look of context menus. Two tests that asserted a 31 px row now assert 32 px, on purpose.

🤖 Generated with [Claude Code](https://claude.com/claude-code)
