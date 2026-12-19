## Summary

Tickets: docket-8pu
Design: None: nothing a user sees changes.

The window's journal now records every notice it delivers, not only failures. A missing notice can then be told apart from one that was sent and ignored.

```diff
 docket-wire Detail
+  NoticeSent { subject }        "pull <url>" or "question <id>"; never the notice text
+  Unknown  (#[serde(other)])    a kind from a newer docket; never written
 window: approval delivered (Receipt::Sent)
+  journal NoticeSent
 window: answer delivered
-  journal NoticeFailed on error only
+  journal NoticeSent on success, NoticeFailed on error
 docket ui --summary
-  fails the whole read on an unknown kind
+  skips unknown kinds
```

**The lost answer notice on another machine:** not reproduced here, but every candidate now leaves a distinct trace. Either a `notice_sent` line with no reply from the coordinator (the route went to the wrong terminal), or no line at all (the project was parked, so by design no notice is sent). Logged failures were already journaled and are ruled out.

## Evidence

- `unknown_kinds_are_skipped_and_known_ones_still_render`: an unknown kind between two known lines is skipped, and both known lines render.
- `delivered_answer_is_journaled_without_its_text`: a delivered answer writes `NoticeSent { subject: "question <id>" }` and no failure, and the answer text never appears in the journal.
- `wake::watched_approval` (fake `hc`): after approval, the journal has `NoticeSent { subject: "pull …/pull/7" }`.
- The full gate is recorded with closeout at cb9ba1ce.

## Merge Danger

**Door:** two-way

**Blast Radius:** journal readers

The journal lives in each machine's local state folder. The window and the CLI that read it are the same `docket` binary, so a machine gets the new reader in the same install that starts writing `notice_sent`. No split release is needed. One exception is a rollback: an older `docket` installed after new lines exist fails `docket ui --summary` until those lines rotate out of the journal.

🤖 Generated with [Claude Code](https://claude.com/claude-code)
