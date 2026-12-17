## Summary

Tickets: docket-4bo.16

Design: docket-4bo.16 docket-q-126111732cc60ad6 dd95253dd0aba1cf2268cccc0e91ddaaa074373a2738fafcec9347725c8f043f Same, marked

Visual change: docket-4bo.16/far-go-658: narrow far tab, Work approvals: the "Actions apply to studio_mac only." line, Approve and Keep in Backlog on each proposal, Approved groups with Remove Go and Move to Backlog, and a receipt naming the machine with Undo.

Visual change: docket-4bo.16/far-go-1198: the same, wide.

Visual change: docket-4bo.16/far-limits-658: narrow far tab: the build limit menu for the selected machine, repo and global, with Clear.

Visual change: docket-4bo.16/far-limits-1198: the same, wide.

Visual change: docket-4bo.16/far-triage-658: narrow far tab, Timeline: the shared triage tools (Still wanted, Close stale) on the hovered row.

Visual change: docket-4bo.16/far-triage-1198: the same, wide.

Approving work on another machine, your pick "Same, marked": another machine's tab uses the same Work approvals, build limit and triage controls as Local, under a line that says "Actions apply to NAME only.", and every receipt names the machine.

```text
far tab (selected machine)
  Decisions > Work approvals   Approve, Approve all ready (preview IDs, Confirm or Cancel), Remove Go, Move to Backlog
  Build limit                  repo or global; 0 pauses, Clear unsets
  Timeline triage              Still wanted, Close stale (refused while children are open)
  receipt "Approved 4 on studio_mac"  Undo only if nothing changed since
far machine, on each request   rechecks under its own lock; a stale version, running build,
                               changed membership or incomplete proposal is refused, nothing written
far ready notices              that machine's coordinator is woken once when approved work settles;
                               the desktop alert here names the machine
```

Keep in Backlog stays disabled from another machine, with the reason shown. Merged and closed pull request wakes are docket-4bo.17; the rest of the far tab's layout is docket-21m.

Local approval, batch approval, Undo, parking and triage now run through shared writers (moved, not rewritten); every existing local test passes unchanged.

## Try it

After the merge, with work_mac updated: on its tab pick a throwaway project with exactly two ready, unapproved tasks and no running builds. **Decisions → Work approvals → Approve all ready**, check that exactly those two IDs are listed, **Confirm**, then **Undo** on the work_mac receipt. Both go back to the ready list; Local is unchanged.

## Evidence

Captured: df8fcecd5ad17f25c8b9a8ea1dd5357318a28d94 3414d2ca21af4b428969e3a78f562bfc728a0498

Offscreen renders with made-up data (machine `studio_mac`) at both widths, before and after, for Work approvals, build limits and triage. Before is the base without this change, with the same made-up data. After uses the current far navigation and coordinator line rather than the mockup's, and shows the Timeline with its first row hovered.

- Command-line tests with throwaway repositories and a fake Herdr cover duplicate replies and lookup after restart; stale versions, reused IDs, running and unknown builds and changed membership; a replacement approval Undo must not remove; inherited approvals; triage; both limits; and notify isolation with one guarded paste across duplicate delivery.
- Window tests cover the six views, row reflow and Tab order at both widths, preview, Cancel and Confirm, lookup and Undo, limits and Timeline confirmation.
- `scripts/gate.sh` exited 0 (598 window tests, 20 remote integration tests).

**Not verified:** a real work_mac run, a killed process mid-write, a real network, or an end-to-end desktop alert. A request whose reply is lost stays pending until looked up; it is never replayed automatically.

## Merge Danger

**Door:** two-way

**Blast Radius:** approvals

Local and far approval share the most-used write path in docket; its existing tests pass unchanged.

🤖 Generated with [Claude Code](https://claude.com/claude-code)
