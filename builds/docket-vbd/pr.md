## Summary

```diff
 docket stalled: Go ticket blocked by a ticket in another repo
   blocker is in Backlog
-    -> stalled "blocked by <id>, which is in Backlog"
+    an open owner step or question in that repo names the blocker or its epic
+      -> blocked_by "waiting for <ask id>"
+    no such ask
+      -> stalled, as before
```

Tickets: docket-vbd

A coordinator can't put a hold on a blocked ticket, so a Go ticket whose blocker sat in Backlog showed as stalled even when the owner had already been asked for that blocker's Go. The dotfiles Stop hook then blocked on every turn. Now `docket stalled` reads the open owner steps and questions in the blocker's repo. If one names the blocker or one of its ancestor epics, by its ticket or its evidence, the ticket counts as waiting on that ask.

- `docket-core`: foreign blockers carry their ancestor epics; `stalled::foreign_asks` reads open asks only in repos that hold an open blocker of approved work. An unreadable repo adds nothing, so its blocker stays stalled.
- No new accounted kind (it reuses `blocked_by`), so `docket contract --json` is unchanged. `docket hold` is untouched.

## Evidence

- **Before:** in `~/dev/dotfiles`, dot-uef.6 to .9 showed `{"kind":"stalled","root":"sk-ax0.1","why":"blocked by sk-ax0.1, which is in Backlog"}` while skills' step sk-s-75f067ee50574496 asked for Go on sk-ax0.
- **After:** `crates/docket-cli/tests/stalled_asks.rs` runs the binary against two scratch repos: `stalled` with no ask, then `blocked_by` with the step ID after `docket step create --ticket <blocker's epic>` in the blocker's repo, then `stalled` again once the step is done. `crates/docket-core/tests/stalled.rs` adds cases for an ask naming the blocker or its epic by ticket or evidence, a question, an ask naming something else, and an ask in another repo. `scripts/gate.sh` passed at the pinned head.
- The live dotfiles case has since cleared on its own (the owner gave sk-ax0 Go), so it can't show the fix any more.

Not covered here, noted for follow-up: a Backlog blocker in the *same* repo with an open ask still shows stalled, and the window's stalled list doesn't read foreign asks yet.

## Merge Danger

**Door:** two-way

**Blast Radius:** small

Read-only accounting. One extra read of question and step records per `stalled` call, only in repos that hold an open blocker of approved work. No stored data or output shape changes.

🤖 Generated with [Claude Code](https://claude.com/claude-code)
