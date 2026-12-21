## Summary

Tickets: docket-4kb.21

In Decisions → Pull requests, the pull requests you can act on come first. You said: "in the prs tab, we should prioritize those we can take action on to the top".

```diff
 Pull requests, one project and All projects
-  oldest first, whatever their state
+  1. the ones you can Approve now
+  2. the ones with another action for you (Send back, Send again, Review in Questions)
+  3. the ones waiting on something else (checking pictures, already approved, sent back)
+  oldest first inside each group
+  a card never moves while the pointer is over the list or a card has keyboard focus; it moves when you leave
```

Order only: no card, button, colour or heading changes, and when you may approve is unchanged. The count on the tab is unchanged too: it already counts the pull requests with something for you to do (4 of 6 in the pictures), not all open ones.

## Try it

After this is installed: Decisions → Pull requests, for one project and then All projects. The cards with a filled or outlined Approve are on top, then the ones offering Send back, then the rest.

## Evidence


Captured: 1ac434d970db6621fd9838393bb47fb98e8b1997 ba87b52eb3b5ab06f2060c3d73b8bb921ebaf644

Offscreen renders of the whole window with six made-up pull requests, numbered in age order. Before they read 1 to 6; after they read 4, 6, 2, 1, 3, 5.

| Change | Before | After |
| --- | --- | --- |
| order-658 | ![before](https://github.com/rpmessner/docket/blob/e15a6381f79f39844d76f5bf01d740bb4cc5e4e1/docket-4kb.21/order-658/built-before.png?raw=true) | ![after](https://github.com/rpmessner/docket/blob/e15a6381f79f39844d76f5bf01d740bb4cc5e4e1/docket-4kb.21/order-658/built-after.png?raw=true) |
| order-1198 | ![before](https://github.com/rpmessner/docket/blob/e15a6381f79f39844d76f5bf01d740bb4cc5e4e1/docket-4kb.21/order-1198/built-before.png?raw=true) | ![after](https://github.com/rpmessner/docket/blob/e15a6381f79f39844d76f5bf01d740bb4cc5e4e1/docket-4kb.21/order-1198/built-after.png?raw=true) |

- Tests: twelve pull requests covering every state, in one project and across two: the rendered order is the three groups, oldest first in each. Pressing the mouse on one card while a refresh makes another ready records the approval for the card pressed; the ready card moves up when the pointer leaves. Tab follows the order shown.
- `scripts/gate.sh` exited 0 (537 window tests).

**Not verified:** not tried in your real window or against real pull requests.

## Merge Danger

**Door:** two-way

**Blast Radius:** small

The order of cards in one tab. The sort is applied when drawing; the stored list, approval checks and what is sent are untouched.

🤖 Generated with [Claude Code](https://claude.com/claude-code)
