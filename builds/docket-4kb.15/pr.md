## Summary

Tickets: docket-4kb.15

Design: docket-4kb.15 docket-q-adf51b5dc284c5fa 21f7e24dc7b0fe876b0e6a052db9f20db223c30e997458d11a60239bc8a717b5 Direct

Visual change: docket-4kb.15/footer-658-well: narrow window, all well: the coordinator's name with Focus on the left; running builds and the build limit menu on the right.

Visual change: docket-4kb.15/footer-658-attention: narrow window, attention: Herdr offline in amber, a red "3 stalled" chip, the status message, and Set build limit.

Visual change: docket-4kb.15/footer-658-none: narrow window, no coordinator: Start coordinator in the same place.

Visual change: docket-4kb.15/footer-1198-well: wide split, all well.

Visual change: docket-4kb.15/footer-1198-attention: wide split, attention.

Visual change: docket-4kb.15/footer-1198-none: wide split, no coordinator.

The footer is your pick, "Direct".

```diff
 footer (one 44 px panel)
-  loose text and buttons: coordinator picker, actions, limit steppers, counts, messages
+  left: the coordinator's name beside its one action (Focus, Start coordinator or Resume coordinator)
+  right: running builds, then the build limit as a menu holding the global and project steppers
+  stalled: a red chip, shown only above zero; its tooltip says where to look (Work approvals → Stuck)
+  Herdr offline and an unset limit in amber; everything else quiet
+  a long status message ends in an ellipsis with the full text on hover
```

Red means stalled or failed, amber means waiting on something you can change. What the limit does and what counts as stalled are unchanged. The stalled chip is not a button, because the old count had no action either.

## Try it

After this is installed: look at the footer. Click the build limit on the right to change it. Hover the red chip, when there is one, for where the stalled tickets are.

## Evidence

Captured: a5f7de3d12923a8e0ec0ad565f48a89f28c9bf8f 9e52af6a128631feded91d81d094afbbf5c3ad11

Offscreen renders of the whole window with made-up tickets and a stand-in for Herdr.

| Change | Before | After |
| --- | --- | --- |
| docket-4kb.15/footer-658-well | ![before](https://github.com/rpmessner/docket/blob/273ce7c4aec53fa614cce4607d61200778b702a6/docket-4kb.15/footer-658-well/built-before.png?raw=true) | ![after](https://github.com/rpmessner/docket/blob/273ce7c4aec53fa614cce4607d61200778b702a6/docket-4kb.15/footer-658-well/built-after.png?raw=true) |
| docket-4kb.15/footer-658-attention | ![before](https://github.com/rpmessner/docket/blob/273ce7c4aec53fa614cce4607d61200778b702a6/docket-4kb.15/footer-658-attention/built-before.png?raw=true) | ![after](https://github.com/rpmessner/docket/blob/273ce7c4aec53fa614cce4607d61200778b702a6/docket-4kb.15/footer-658-attention/built-after.png?raw=true) |
| docket-4kb.15/footer-658-none | ![before](https://github.com/rpmessner/docket/blob/273ce7c4aec53fa614cce4607d61200778b702a6/docket-4kb.15/footer-658-none/built-before.png?raw=true) | ![after](https://github.com/rpmessner/docket/blob/273ce7c4aec53fa614cce4607d61200778b702a6/docket-4kb.15/footer-658-none/built-after.png?raw=true) |
| docket-4kb.15/footer-1198-well | ![before](https://github.com/rpmessner/docket/blob/273ce7c4aec53fa614cce4607d61200778b702a6/docket-4kb.15/footer-1198-well/built-before.png?raw=true) | ![after](https://github.com/rpmessner/docket/blob/273ce7c4aec53fa614cce4607d61200778b702a6/docket-4kb.15/footer-1198-well/built-after.png?raw=true) |
| docket-4kb.15/footer-1198-attention | ![before](https://github.com/rpmessner/docket/blob/273ce7c4aec53fa614cce4607d61200778b702a6/docket-4kb.15/footer-1198-attention/built-before.png?raw=true) | ![after](https://github.com/rpmessner/docket/blob/273ce7c4aec53fa614cce4607d61200778b702a6/docket-4kb.15/footer-1198-attention/built-after.png?raw=true) |
| docket-4kb.15/footer-1198-none | ![before](https://github.com/rpmessner/docket/blob/273ce7c4aec53fa614cce4607d61200778b702a6/docket-4kb.15/footer-1198-none/built-before.png?raw=true) | ![after](https://github.com/rpmessner/docket/blob/273ce7c4aec53fa614cce4607d61200778b702a6/docket-4kb.15/footer-1198-none/built-after.png?raw=true) |

- Four of the six after pictures match the picked pictures to the pixel in the footer; the two attention ones differ as listed below.
- Tests: Tab goes header, footer, then the limit menu's steppers, forward and back, with the top bar from pull request 244; every state (no coordinator, running, ended, Herdr unavailable, limit unset, limit reached, three stalled, All projects); the limit menu's steppers change the same values as the old controls; the chip appears only above zero; the longest message fits or shortens at 658 and at the minimum pane.
- `scripts/gate.sh` exited 0 (557 window tests).

**Different from the picture you picked:** "Herdr offline" is amber where the picture had it grey, following your rule that colour carries information. Counts in the made-up data differ by three because the fixture really approves three tickets to produce the stalled count.

**Known mismatch, not changed here:** the footer's stalled number can be higher than the Stuck group in Work approvals, because the footer also counts idle design tickets that Work approvals lists as quiet since pull request 236. Filed as docket-4kb.22.

**Not verified:** not tried in your real window or with Herdr really unavailable.

## Merge Danger

**Door:** two-way

**Blast Radius:** small

The footer. Build limit changes go through the same handlers.

🤖 Generated with [Claude Code](https://claude.com/claude-code)
