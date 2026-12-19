## Summary

Tickets: docket-4kb.8

Design: docket-4kb.8 docket-q-96eda86d539ebbe5 d3dcd1b82192191ff54726214e2bc7b284eac724e2564421afbd66e02f020be4 Button in the ticket

Visual change: docket-4kb.8/reader-658: narrow: an opened ticket shows a "Move to Backlog" button beside the Approval menu.

Visual change: docket-4kb.8/reader-1198: the same in the wide split.

Visual change: docket-4kb.8/row-658: the Board: unchanged, as picked.

Move to Backlog is a visible button on every opened ticket. You reported three times that you could not find it, last: "backlogging items is still not in the interface as something the owner can do". This builds your pick, "Button in the ticket".

```diff
 an opened ticket's header
-  [ Approval v ]                      Move to Backlog only inside the menu
+  [ Move to Backlog ] [ Approval v ]  the same button Work approvals rows use
 the Approval menu
-  ..., Move to Backlog
+  ... (the duplicate item is gone; its other choices stay)
```

I reproduced what you hit with a copy of this project's tickets: in all 13 ways of opening a ticket (from the Board, List, Graph, a step, Work approvals) the action was inside the Approval menu and never on the screen. The button uses the existing action: same checks, same optional reason, same Undo.

## Try it

After this is installed: open any ticket you have approved, from the Board or the List. "Move to Backlog" is beside Approval. Press it; the ticket is parked and Undo is offered.

## Evidence

Captured: 7f8413e5b1b02374f39e535c524f86781cb5ea55 929e80059a8849674d9ecc67c0ece385ea5b159c

Offscreen renders of the whole window with made-up tickets.

| Change | Before | After |
| --- | --- | --- |
| docket-4kb.8/reader-658 | ![before](https://github.com/rpmessner/docket/blob/44a9f3c2e6db3b6f580425299ced2392a74a2ab3/docket-4kb.8/reader-658/built-before.png?raw=true) | ![after](https://github.com/rpmessner/docket/blob/44a9f3c2e6db3b6f580425299ced2392a74a2ab3/docket-4kb.8/reader-658/built-after.png?raw=true) |
| docket-4kb.8/reader-1198 | ![before](https://github.com/rpmessner/docket/blob/44a9f3c2e6db3b6f580425299ced2392a74a2ab3/docket-4kb.8/reader-1198/built-before.png?raw=true) | ![after](https://github.com/rpmessner/docket/blob/44a9f3c2e6db3b6f580425299ced2392a74a2ab3/docket-4kb.8/reader-1198/built-after.png?raw=true) |
| docket-4kb.8/row-658 | ![before](https://github.com/rpmessner/docket/blob/44a9f3c2e6db3b6f580425299ced2392a74a2ab3/docket-4kb.8/row-658/built-before.png?raw=true) | ![after](https://github.com/rpmessner/docket/blob/44a9f3c2e6db3b6f580425299ced2392a74a2ab3/docket-4kb.8/row-658/built-after.png?raw=true) |

- The after pictures are identical to the pictures you picked.
- Tests: the button is visible without opening a menu for every way of opening a ticket, for a ticket approved on its own, one approved through its epic, and an undecided one; clicking parks it and Undo restores it; keyboard activation; it is absent for closed, already parked and building tickets, as the menu item was.
- A header fault found on the way and fixed: a very long title pushed the controls out of a 90 px scroll area.
- `scripts/gate.sh` exited 0.

**Different from the picture you picked:** nothing.

**Not verified:** not tried in your real window. One existing limit, unchanged: for an old ticket that never had an approval, Undo after parking is refused by a rule in the core, and the window does not explain why.

## Merge Danger

**Door:** two-way

**Blast Radius:** small

The ticket reader's header. The parking action itself is unchanged.

🤖 Generated with [Claude Code](https://claude.com/claude-code)
