## Summary

Tickets: docket-yye
Design: docket-yye docket-q-bbfec99f856f8332 9a1b26877f6c168f2b11285039e2cb02945ac85184a8dd29b1caa85f18dac16a Icons and shortcut hints
Visual change: docket-yye/board: Open the clicked ticket or its waiting question from the card.
Visual change: docket-yye/list: Open the clicked list row without first changing selection.
Visual change: docket-yye/chip: Switch to a project or pin/unpin its chip.
Visual change: docket-yye/disabled: Omit unavailable actions. This failing PR has no screenshots; the menu offers navigation and Send back, not View screenshots or Approve.
Visual change: docket-yye/edges: Flip above and left near the bottom-right corner and shorten long evidence names in the middle.

Right-click menus across the window, in the style you picked (an icon per action, a shortcut hint where the action has one).

```text
right-click on            offers
  a Board card / List row   Open ticket · Open question (when one is waiting)
  a project chip            Switch to it · Pin / Unpin
  an inactive tab           Open it
  a question's evidence     Open each file (long names shortened in the middle)
  a Your steps command      Copy command
  a linked ticket           Preview ticket
  a pull request card       navigation · View screenshots · Send back for a fix (only those available)
  selected text             Copy  Ctrl+C   (replaces the card's menu)
  empty space               nothing

keys     Shift+F10 or Menu opens on the focused item · arrows move · Enter picks · Escape closes
never    Approve, Accept, answer a question, Done on a step, or Go: those stay as buttons you click on purpose
safety   the action re-checks what is under it when you pick; if the item changed since the menu opened, nothing happens
```

**Merge the Herdr look (182) first.** This branch contains it; until 182 is merged this pull request's diff shows both.

## Try it

After 182 and this are installed: right-click a Board card that has a waiting question, press Down then Enter, and you land on that question. Select some text in a ticket and right-click inside the selection: you get Copy instead.

## Evidence

Captured: a5a5a3687be66985c669b0c048190787a13ae26a 0c3b617674782db7e93218cb6eaf6ddbd9f60eff (offscreen renders on the Herdr look, made-up data). Before is the same fixture on the same version with the menu closed; After is a real right-button press.

| Change | Before | After |
| --- | --- | --- |
| docket-yye/board | ![before at 658](https://github.com/rpmessner/docket/blob/0dc7ad0366b04369df74a4b9e78a1feb8b349ea1/docket-yye/board/658-before.png?raw=true) | ![after at 658](https://github.com/rpmessner/docket/blob/0dc7ad0366b04369df74a4b9e78a1feb8b349ea1/docket-yye/board/658-after.png?raw=true) |
| docket-yye/board | ![before at 1198](https://github.com/rpmessner/docket/blob/0dc7ad0366b04369df74a4b9e78a1feb8b349ea1/docket-yye/board/1198-before.png?raw=true) | ![after at 1198](https://github.com/rpmessner/docket/blob/0dc7ad0366b04369df74a4b9e78a1feb8b349ea1/docket-yye/board/1198-after.png?raw=true) |
| docket-yye/list | ![before at 658](https://github.com/rpmessner/docket/blob/0dc7ad0366b04369df74a4b9e78a1feb8b349ea1/docket-yye/list/658-before.png?raw=true) | ![after at 658](https://github.com/rpmessner/docket/blob/0dc7ad0366b04369df74a4b9e78a1feb8b349ea1/docket-yye/list/658-after.png?raw=true) |
| docket-yye/list | ![before at 1198](https://github.com/rpmessner/docket/blob/0dc7ad0366b04369df74a4b9e78a1feb8b349ea1/docket-yye/list/1198-before.png?raw=true) | ![after at 1198](https://github.com/rpmessner/docket/blob/0dc7ad0366b04369df74a4b9e78a1feb8b349ea1/docket-yye/list/1198-after.png?raw=true) |
| docket-yye/chip | ![before at 658](https://github.com/rpmessner/docket/blob/0dc7ad0366b04369df74a4b9e78a1feb8b349ea1/docket-yye/chip/658-before.png?raw=true) | ![after at 658](https://github.com/rpmessner/docket/blob/0dc7ad0366b04369df74a4b9e78a1feb8b349ea1/docket-yye/chip/658-after.png?raw=true) |
| docket-yye/chip | ![before at 1198](https://github.com/rpmessner/docket/blob/0dc7ad0366b04369df74a4b9e78a1feb8b349ea1/docket-yye/chip/1198-before.png?raw=true) | ![after at 1198](https://github.com/rpmessner/docket/blob/0dc7ad0366b04369df74a4b9e78a1feb8b349ea1/docket-yye/chip/1198-after.png?raw=true) |
| docket-yye/disabled | ![before at 658](https://github.com/rpmessner/docket/blob/0dc7ad0366b04369df74a4b9e78a1feb8b349ea1/docket-yye/disabled/658-before.png?raw=true) | ![after at 658](https://github.com/rpmessner/docket/blob/0dc7ad0366b04369df74a4b9e78a1feb8b349ea1/docket-yye/disabled/658-after.png?raw=true) |
| docket-yye/disabled | ![before at 1198](https://github.com/rpmessner/docket/blob/0dc7ad0366b04369df74a4b9e78a1feb8b349ea1/docket-yye/disabled/1198-before.png?raw=true) | ![after at 1198](https://github.com/rpmessner/docket/blob/0dc7ad0366b04369df74a4b9e78a1feb8b349ea1/docket-yye/disabled/1198-after.png?raw=true) |
| docket-yye/edges | ![before at 658](https://github.com/rpmessner/docket/blob/0dc7ad0366b04369df74a4b9e78a1feb8b349ea1/docket-yye/edges/658-before.png?raw=true) | ![after at 658](https://github.com/rpmessner/docket/blob/0dc7ad0366b04369df74a4b9e78a1feb8b349ea1/docket-yye/edges/658-after.png?raw=true) |
| docket-yye/edges | ![before at 1198](https://github.com/rpmessner/docket/blob/0dc7ad0366b04369df74a4b9e78a1feb8b349ea1/docket-yye/edges/1198-before.png?raw=true) | ![after at 1198](https://github.com/rpmessner/docket/blob/0dc7ad0366b04369df74a4b9e78a1feb8b349ea1/docket-yye/edges/1198-after.png?raw=true) |

- 18 menu tests (6 on the state table, 12 rendered): real right presses, keyboard open, move and pick, dismissal on blur and Escape, edge flipping, and a changed evidence link not being followed.
- `scripts/gate.sh` exits 0 at this head.

**Not verified:** not yet tried in a real window by hand; that is the Try it above once installed.

## Merge Danger

**Door:** two-way

**Blast Radius:** small

Adds right-button handling to every screen. No approval, answer or completion is reachable from a menu.

🤖 Generated with [Claude Code](https://claude.com/claude-code)
