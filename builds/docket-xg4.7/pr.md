## Summary

Tickets: docket-xg4.7
Design: docket-xg4.7 docket-q-9a71ca329a261248 0ddb4dc66ec8311220d1a8f260e91f142b66ae7c8eb8772cafbd6150946a5bae Quiet close
Visual change: docket-xg4.7/1198-dark: every Backlog row has one top-aligned right-hand action column, approval buttons first and Close as stale as a quiet link below; All projects, 1198 dark.
Visual change: docket-xg4.7/1198-light: the same at 1198 light.
Visual change: docket-xg4.7/658-dark: the same at 658 dark.
Visual change: docket-xg4.7/658-light: the same at 658 light.

```diff
 Backlog row
-  id · Parked date / title / reason      [Approve] [Close as stale]   (horizontal ghosts, jagged stacks)
+  id · Parked date / title / reason      [ Approve            ]
+                                         [ Use epic approval  ]  (epic children: primary, then Approve secondary)
+                                              Close as stale       (quiet underlined link)
+  one 156 px column, top-aligned, in per-repo and All projects views
```

Rows awaiting a proposal show the locked button in the same column.

## Evidence

Captured: 20a275bb2f500a0759ac8e7eacf4417d186e349e 36f661c6b80f5d419beac5355c654d8b41ebd583

Made-up data (harbour, lantern), 658 and 1198, dark and light.

- Real-render window tests: column alignment, top alignment, button geometry and rendered fills across standalone, epic-child, new-undecided, locked-proposal and confirming-close rows, in per-repo and All projects views, dark and light, 658 and 1198.
- Full gate recorded with closeout at the head.

## Merge Danger

**Door:** two-way

**Blast Radius:** Backlog

Layout only; what each button does is unchanged.

🤖 Generated with [Claude Code](https://claude.com/claude-code)
