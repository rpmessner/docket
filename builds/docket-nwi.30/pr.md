## Summary

Tickets: docket-nwi.30
Design: None: nothing a user sees changes.

**Stacked on #485: merge #485 first.** Until then this PR's diff also shows #485's changes.

An idle window stops re-ranking slots from scratch every 3 seconds when nothing it depends on has changed.

```diff
 window slot poll, every 3 s
+  tickets/steering files: same identity, size and change times -> reuse validated snapshot
   still read: Herdr builds, holds, owner decisions, Git collision evidence
+  under the machine lock, reuse the previous rank only if
+    normalized inputs and history revision match,
+    the previous rank wrote no history lines,
+    and no grant or roster deadline has passed
+  a reused rank sends no notices
 CLI coordinator path, rank policy, history format, poll intervals: unchanged
```

## Evidence

Private headless Sway, 300 tickets, 8.4 MB wait history, fake `gh` and `hc`, unoptimized builds, 65 s idle.

| | Ranking on | Ranking off | Cost of ranking | Ticket reads |
| --- | ---: | ---: | ---: | ---: |
| #485 | 5.21% | 3.72% | 1.49 points | 6,000 |
| This branch | 4.63% | 3.75% | 0.88 points | 0 |

- **Before:** the unchanged-input test failed: the second poll loaded the same ticket again.
- **After:** 8 slot tests pass, covering an in-place ticket edit, a new hold, a new Herdr build, another reader's history append, a changed limit, and the exact expiry of guaranteed and lent grants. Removing the deadline check made both expiry tests fail on the old grant count.
- Gate (`scripts/gate.sh` with a scratch `XDG_RUNTIME_DIR` and `HC_SOCKET` and no real `hc` on PATH, while docket-nwi.31 is open) exit 0 at 2e657c60, stacked on #485, base 40833877.
- **Not verified:** an installed release build, native macOS, the owner's window. Linked or unreadable checkouts fall back to full validation.

## Merge Danger

**Door:** two-way

**Blast Radius:** slot-grants

A stale reused rank could hold or miss a slot until the next real change or deadline; the reuse rules and expiry tests guard that.

🤖 Generated with [Claude Code](https://claude.com/claude-code)
