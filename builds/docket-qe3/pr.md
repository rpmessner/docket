## Summary

Tickets: docket-qe3

Design: None: nothing a user sees changes.

Pressing Focus on another machine's project whose chat session is gone now asks that machine to start the chat beside its coordinator, instead of only warning.

```diff
 Focus on a far project
   recheck the reviewed store, version and live pair
-  chat missing -> warn, show the coordinator
+  chat missing, coordinator live -> one start_chat action, pinned to that coordinator's address
+    far docket: reserve the request, run the paired launcher headless with --expect,
+                verify both roles and addresses in Herdr, receipt the chat
+    here: focus only a chat named in a matching receipt
+  refused, lost or uncertain -> warn, show the coordinator; never resend
```

It never starts, replaces or resumes a coordinator, and a double press while the first is in flight is refused.

The far launcher needs a headless `--expect` mode that the skills repo does not have yet (sk-dt7, contract in the build report). Until it lands, the far side refuses and Focus falls back exactly as today.

## Evidence

- Before: the fake far machine answered `Coordinator action unavailable` and Focus sent nothing. After: nine far coordinator tests and two Focus tests pass, including `start_chat_cannot_create_or_replace_a_coordinator`, `start_chat_pins_the_reviewed_coordinator_and_receipts_the_chat_once` and `missing_chat_starts_once_and_focus_uses_only_a_confirmed_chat`.
- Replaying the same request returns the original receipt with no second launch; an already paired project refuses another start.
- `scripts/gate.sh` exited 0.
- Not tried against work_mac: it has no real project with a coordinator yet, and the skills launcher change is not out.

## Merge Danger

**Door:** two-way

**Blast Radius:** far Focus (fails closed until sk-dt7)

🤖 Generated with [Claude Code](https://claude.com/claude-code)
