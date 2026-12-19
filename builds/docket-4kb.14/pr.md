## Summary

Tickets: docket-4kb.14

Design: docket-4kb.14 docket-q-cff657d3ca8b54d2 22584a34e872ba3ff4208c7834e503f12089f80ae7b07cd9166d0f9dcbef1709 Tabs

Visual change: docket-4kb.14/topbar-658: narrow window: machines on the left and projects on the right are both tabs; the selected one in each group has blue text and an underline; a separate Projects button opens the picker.

Visual change: docket-4kb.14/topbar-1198: the same in the wide split, with an unreachable machine named as such.

The top bar is your pick, "Tabs". You said: "in the header, looks like we have opposing idioms for determining what's selected".

```diff
 top bar
-  machines: the selected one is the filled button
-  projects: the others are filled buttons, the selected one is plain with a chevron
+  machines and projects are both tabs; the selected tab in each has blue text, a quiet wash and an underline
+  the full picker opens from its own "Projects" button at the end
+  an unreachable machine says "Unreachable" and cannot be selected; a selected one that drops keeps its state and Retry
+  with one machine, Local is a status (icon, health, count), not a lone tab
 Add machine form, Refresh, Retry, pin and park
+  use the kit's controls
```

Which machines and projects are listed, their order and what the counts mean are unchanged.

## Try it

After this is installed: look at the top bar. The project you are on is underlined; click another project's tab to switch; click Projects for the full picker.

## Evidence

Captured: 1ac434d970db6621fd9838393bb47fb98e8b1997 9266ede7132480258b4025c85e1ea74c65184c89

Offscreen renders of the whole window with made-up tickets, five projects and an unreachable second machine.

| Change | Before | After |
| --- | --- | --- |
| docket-4kb.14/topbar-658 | ![before](https://github.com/rpmessner/docket/blob/c37e0ffcac910051fd252579bb73110befa6ac53/docket-4kb.14/topbar-658/built-before.png?raw=true) | ![after](https://github.com/rpmessner/docket/blob/c37e0ffcac910051fd252579bb73110befa6ac53/docket-4kb.14/topbar-658/built-after.png?raw=true) |
| docket-4kb.14/topbar-1198 | ![before](https://github.com/rpmessner/docket/blob/c37e0ffcac910051fd252579bb73110befa6ac53/docket-4kb.14/topbar-1198/built-before.png?raw=true) | ![after](https://github.com/rpmessner/docket/blob/c37e0ffcac910051fd252579bb73110befa6ac53/docket-4kb.14/topbar-1198/built-after.png?raw=true) |

- The after pictures match the pictures you picked to the pixel, apart from one antialiasing pixel and the made-up question number.
- Tests: exactly one selected tab per group in every state (one machine, three with one unreachable, six projects with overflow, All projects); an unreachable machine refuses click and Enter; the picker opens from the Projects button and from its key; a long project name ends in an ellipsis without hiding the Projects button at 658.
- `scripts/gate.sh` exited 0 (539 window tests).

**Different from the picture you picked:** nothing visible.

**Not verified:** not tried in your real window or with a second real machine.

## Merge Danger

**Door:** two-way

**Blast Radius:** medium

The top bar, which is how you switch project and machine. Switching goes through the same handlers as before.

🤖 Generated with [Claude Code](https://claude.com/claude-code)
