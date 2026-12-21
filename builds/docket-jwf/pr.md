## Summary

Tickets: docket-jwf
Design: None: nothing a user sees changes.

Right-clicking near the top of a text field opened the menu of whatever was behind it (on a question card, the evidence menu) instead of Cut, Copy, Paste and Select All. The editor registered its click area with a canvas that sat after the field's padding and text, about 30px lower than the drawn box. Anchoring that canvas to the field fixes it for every text field, since they all render through `Editor::render`.

```diff
 Editor::render
   field (padding, border, text)
     canvas  -> EditorSpots (right-click hit test), input handler bounds
-      .absolute().size_full()   // sat below the padding and text: (+8, +29)
+      .absolute().inset_0()     // covers the drawn field
```

## Try it

Right-click the top edge of the "Or write an answer" box on a question card. Cut, Copy, Paste and Select All open. Right-clicking elsewhere on the card still opens its evidence menu.

## Evidence

Real pointer input in a headless sway with a scratch window and made-up data, right-click 2px inside the answer box's top edge:

| Before | After |
| --- | --- |
| ![before](https://github.com/rpmessner/docket/blob/1dd976120c0ab0682117ee41a11bca056ec3ddb0/docket-jwf/before-top-edge.png?raw=true) | ![after](https://github.com/rpmessner/docket/blob/1dd976120c0ab0682117ee41a11bca056ec3ddb0/docket-jwf/after-top-edge.png?raw=true) |

- New window test right-clicks 2px inside the top and bottom edges of the answer box and of the list search: it fails before the fix ("menu Paste gone") and passes after. Menu tests 33/33.
- Why earlier probes missed it: they clicked the middle of the field, where the shifted area still overlapped.
- Not checked on the Mac itself. GPUI's macOS layer turns a two-finger tap and a Ctrl+click into the same right click, and work_mac's coordinator ran the menu and editor tests there at cd47da01.
- Full gate recorded with closeout at the head.

## Merge Danger

**Door:** two-way

**Blast Radius:** text fields

Input method (IME) candidate windows now anchor to the drawn field, which is where they belong.

🤖 Generated with [Claude Code](https://claude.com/claude-code)
