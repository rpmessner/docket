## Summary

Tickets: docket-4kb.24

Rows no longer change size under the pointer. You said: "if you look here, the outline is taking up space, so the page reflows when an element gets outlined".

**Cause.** Not the outline: its 1 px border is always there, drawn in the background colour until hover. The copy-number button from pull request 247 was the cause. At rest it sat in a zero-width wrapper outside the layout; on hover or keyboard focus it joined the layout, and its 32 px height stretched the 18 px number line.

```diff
 copy-number button beside a ticket number
-  on hover or focus it enters the layout: the number line grows from 18 px to 32 px, the row grows, everything below moves
+  it sits in an 18 px slot centred on the line; the 32 px click target is unchanged and overlaps without pushing
+  rows at rest are exactly the size they were
```

## Try it

After this is installed: move the pointer down the Board's epic rows, then the cards, Backlog and Work approvals. The outline and the copy icon appear; nothing below moves.

## Evidence


Captured: 289473d5d06b29f04be24cf1aa9b6b5695aa513b 8f8b287c8394b427d063b717bcaa462114627508

Offscreen renders of the wide window with made-up epics, the pointer on the first row. Before, the second row sits lower; after, it does not move.

| Change | Before | After |
| --- | --- | --- |
| hover-1198 | ![before](https://github.com/rpmessner/docket/blob/cf89c3a72b1c31ff7cc1ccbe12054f7d885c2c77/docket-4kb.24/hover-1198/built-before.png?raw=true) | ![after](https://github.com/rpmessner/docket/blob/cf89c3a72b1c31ff7cc1ccbe12054f7d885c2c77/docket-4kb.24/hover-1198/built-after.png?raw=true) |

- **Before**, measured by a new test on the unfixed code at 1198: Board epic row 54 px at rest, 68 px hovered, the next row pushed down 14 px; Work approvals row 419 → 433 px; Backlog row 85.5 → 98 px.
- **After:** 54 px in both states and the next row does not move.
- One table-driven test now checks the row's size and the next row's position at rest, on hover, over the Copy button and with keyboard focus, at 658 and 1198, for: Board active epic, Board finished epic, Board card, Backlog, Work approvals, Timeline, List. All pass. Adding a row kind is one line.
- `scripts/gate.sh` exited 0 (562 window tests).

**Not verified:** not tried in your real window. The Inbox rows are not in the table yet; that tab is not merged.

## Merge Danger

**Door:** two-way

**Blast Radius:** small

One wrapper around the copy-number button. Its click target, tooltip and what it copies are unchanged, by the existing tests.

🤖 Generated with [Claude Code](https://claude.com/claude-code)
