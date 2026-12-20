## Summary

Tickets: docket-xg4.25
Design: docket-xg4.25 docket-q-90c587b84116eefc 178be55db877d08f8677ab4dbc0d6d7dddf381c202295c232f8c8bcccce8ffc5 Inline labels
Visual change: docket-xg4.25/queue-1198: All projects Pull requests reads as a decision queue at 1198: one Refresh with the oldest read, waiting cards oldest first across projects with a repo chip after the branch, then sent-back cards under thin repo rules.
Visual change: docket-xg4.25/queue-658: the same queue at 658.

```diff
 All projects > Decisions > Pull requests
-  one section per project, each with its own Refresh
+  N waiting · Oldest first            read Ns ago  [Refresh]
+  waiting cards, oldest first across projects   (repo chip after the branch)
+  ── harbor ──  sent-back cards
+  ── kiln ──    sent-back cards
```

The queue uses the same card as each project's own Pull requests tab. Approve and Send back still act on the card's own project, including when two projects share a pull request number.

## Evidence

Made-up data, native window, 1280 tall.

Captured: 9d4c274f6ca2c06c0f2a86c626ce7ad56c5a7cfc a7c9d095081701fb6e0f6a0f7a07e909dbdbad54

| Change | Before | After |
| --- | --- | --- |
| docket-xg4.25/queue-1198 | ![before](https://github.com/rpmessner/docket/blob/cef7cc0cbeadb082741d153bbd789506d3481a58/docket-xg4.25/queue-1198/before.png?raw=true) | ![after](https://github.com/rpmessner/docket/blob/cef7cc0cbeadb082741d153bbd789506d3481a58/docket-xg4.25/queue-1198/after.png?raw=true) |
| docket-xg4.25/queue-658 | ![before](https://github.com/rpmessner/docket/blob/cef7cc0cbeadb082741d153bbd789506d3481a58/docket-xg4.25/queue-658/before.png?raw=true) | ![after](https://github.com/rpmessner/docket/blob/cef7cc0cbeadb082741d153bbd789506d3481a58/docket-xg4.25/queue-658/after.png?raw=true) |

- **Before:** the rendered queue test failed on the tip: the older blocker and the first repo group came after their younger counterparts. The Refresh, picture and chat tests also failed before their changes.
  **After:** 14 All projects tests pass at both widths; the full window run passed 911 tests.
- Gate `nice -n 19 env CARGO_BUILD_JOBS=3 RUST_TEST_THREADS=3 scripts/gate.sh` exit 0 at a7c9d095 on base 9d4c274f.

## Merge Danger

**Door:** two-way

**Blast Radius:** All projects pull requests

The per-project Pull requests tab is unchanged. The empty band under each card's action row is xg4.35's fix (#441's sibling, still held), not this one.

🤖 Generated with [Claude Code](https://claude.com/claude-code)
