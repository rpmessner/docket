## Summary

Tickets: docket-j7g
Design: None: nothing a user sees changes.

Before this change, an Approve clicked while the build's coordinator was unreachable was never delivered, even after the coordinator came back. A new window test found two bugs in the deferred replay (`wake/deferred.rs`):

```diff
 resume (coordinator reachable again)
+  reload waiting rows from disk          the refused approval was written straight to disk,
                                          so the in-memory book never offered it for replay
   replay each waiting approval
     paste to the coordinator
+    on a confirmed paste: journal NoticeSent { subject: "pull <url>" }
                                          same guard as the live tell_pull send
```

`resume_sent_back` already reloaded; the approval path didn't. Routing and wording are unchanged. Replayed question answers had no such gap: they're resent through `deliver`, which already journals. A regression test covers that.

## Evidence

- `approval_made_while_unreachable…` (new, with a fake `hc` whose `get` fails while unreachable):
  - Before the fix it failed at the message assertion: nothing was sent (`left 0, right 1`).
  - With the fix, one message is sent, one `notice_sent` line is journaled, and nothing is resent on two later refreshes.
- Mutation check: removing only the journal line makes the test fail at the journal assertion.
- `resent_answer_is_journaled_once_when_it_is_delivered`: passes.
- `cargo test -p docket-window -- wake approval send_back pulls questions`: 269 passed. The waits use the test's virtual clock, not sleeps.
- The full gate is recorded with closeout at 3e0be073.

This corrects the docket-8pu report (#379), which said deferred approvals go through `tell_pull`.

## Merge Danger

**Door:** two-way

**Blast Radius:** approval delivery

Approvals stuck on disk from earlier unreachable periods will be sent the first time the coordinator is reachable after this installs. Each one is sent once and then dropped from the waiting list.

🤖 Generated with [Claude Code](https://claude.com/claude-code)
