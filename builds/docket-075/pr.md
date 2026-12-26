## Summary

```diff
 stalled accounting for a Go ticket blocked by a Backlog ticket
   blocker in another repo, open owner ask names it      -> blocked_by (vbd, #616)
+  blocker in the same repo, open owner ask names it
+    (by ticket or evidence, or an ancestor epic)        -> blocked_by
 window's stalled list
-  foreign_asks: &[]   (cross-repo asks never counted)
+  same asks as docket stalled, from data the window already holds
```

Tickets: docket-075

docket-vbd fixed the cross-repo case; the same thing happened inside one repo, and the window's stalled list never counted asks at all, so it disagreed with `docket stalled`. The same-repo case reuses vbd's matching rule (now a shared `names_any`) and the existing `blocked_by` kind; the contract is unchanged. The window reads asks from `model.questions` and `model.complete_steps`, so there are no new reads on the UI thread.

## Evidence

- **Before:** a Go ticket waiting on a same-repo Backlog blocker that has an open owner question was listed as stalled; the window listed the cross-repo case as stalled too.
- **After:** `cargo test -p docket-core --test stalled` adds two same-repo tests (asks naming the blocker by ticket, evidence or ancestor epic, as question or step, are waits; closed or unrelated asks stay stalled). `cargo test -p docket-window stalled_asks` covers the window; with its asks emptied, the cross-repo test fails. vbd's `stalled_asks` CLI test still passes. `scripts/gate.sh` passed at the pinned head.

Nothing to try by hand: it needs a stalled ticket with a matching ask.

## Merge Danger

**Door:** two-way

**Blast Radius:** small

`Evidence.foreign_asks` becomes a `Cow`, so an out-of-tree constructor needs `.into()`; the in-tree callers are updated. A same-repo ask naming an ancestor epic marks every Backlog blocker under it as waiting, the same rule vbd set for cross-repo.

🤖 Generated with [Claude Code](https://claude.com/claude-code)
