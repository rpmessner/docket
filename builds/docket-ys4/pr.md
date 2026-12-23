## Summary

You can park a whole epic from the Board: **Move to Backlog** on its row shows what moves and what stays, parks it with one click, and leaves an **Undo**. The Backlog tab shows the parked epic as one card with **Bring back epic**.

```text
Board row  "Move to Backlog"
  confirm   7 tickets move · 1 separately approved stays · 2 running builds are not stopped
  park      saves the group's exact membership and ticket snapshots
  receipt   "Moved Harbor departures and 7 tickets to Backlog."   [Undo]
Backlog    one epic card                                          [Bring back epic]
  restore   only members unchanged since the park; skipped ones are named
```

```diff
 docket triage <id> park            (unchanged cascade, now records the group)
+docket triage <id> bring-back-epic --owner
 docket triage <id> bring-back      (one ticket, unchanged)
```

Tickets: docket-ys4
Design: docket-ys4 docket-q-d68ba376fed429a3 bc1ce3d15c43c48792c418b01e7f3d5e60669e3f815976445a184840733d6a53 Board row
Visual change: docket-ys4/action: **Move to Backlog** sits under each eligible epic's name on its Board row.
Visual change: docket-ys4/confirmation: the inline panel names the epic and shows how many tickets move, stay approved, or have builds that are not stopped.
Visual change: docket-ys4/undo: the Board leaves a receipt with **Undo** and keeps separately approved work visible.
Visual change: docket-ys4/bring-back: Backlog groups the parked tickets into one epic card with **Bring back epic**.

## Try it

After this merges and is installed, open **Board** with the epic rows showing.
1. Choose **Move to Backlog** on an epic, check the counts, and confirm. The row leaves the Board and **Undo** appears; press it and the epic comes back unchanged.
2. Park it again, open **Backlog**, and choose **Bring back epic**. The epic returns to the Board, and any ticket that changed while parked is named as skipped.

Parking does not stop builds that are already running; the confirmation says how many.

## Evidence

- **Differs from the picked pictures:** **Move to Backlog** appears on every eligible epic row, not only the first. The picked mock hard-coded its one demo epic; the approved design gives every eligible epic the row. Only the epic you act on moves, and the other keeps its approval. The Backlog card matches the pick exactly.
- **Real window:** at both widths, a private headless window clicked Move, confirmed, Undo, parked again, and Bring back epic. Disk checks after each step found the epic plus exactly seven parked tickets, or an empty Backlog, as expected. The separately approved ticket and the other epic kept their approvals. Made-up data throughout.
- **Tests:**
  - Core and command-line: full group Undo, an approval changed behind the receipt, stale and superseded receipts, and partial restore naming edited and closed members. One-ticket bring-back is unchanged.
  - Window: the 7/1/2 counts, Escape and Enter, stale Undo, and the named skip after bringing a group back.
  - Each new entry point failed first at its intended seam.
- **Gate:** passed at `43f7fb9`.

Captured: 679b574191c8939b34a607dca786712578865c73 1804fac30f24248674626b6923fd3f271f99c97e

## Merge Danger

**Door:** two-way

The park record is new and optional: parks made before this change keep their existing Backlog look.

**Blast Radius:** medium

It writes ticket approval for a whole group at once. Undo and Bring back recheck the saved membership and each ticket's snapshot under the shared writer lock, and refuse rather than overwrite anything changed since the park.

🤖 Generated with [Claude Code](https://claude.com/claude-code)
