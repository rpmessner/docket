## Summary

Foreman now hears when the owner sets a question aside or sends a pull request back, so its run carries on instead of waiting for good. Coordinators stop getting notices about builds foreman is running. Wire version stays 2, and there are no new messages or fields.

```diff
 connect answer for a question ask
-  SetAside        -> nothing (run waits forever)
+  SetAside        -> unanswered, text "The owner set the question aside.", commit null
 connect answer for a merge ask
+  sent back (owner or docket) -> unanswered, text = reason + owner comment, commit = rejected head
   approved at the pin         -> approved   (unchanged; the only answer that permits a merge)

 pull-time Design check, marked ticket with no pictured Design proposal
+  current owner-written text answer on the ticket -> counts as its Design approval (not an Approve receipt)
   pictured proposal / Design: Specified / pre-start checks -> unchanged

 coordinator notices for a ticket foreman owns (open run, or connected and able to start it)
-  Slot granted, question answered, Approved, Sent back
+  none (coordinator-run work keeps its notices)
```

After an `unanswered` send-back the merge ask is finished. Foreman fixes the work and asks again with a new ask ID at the new head. Field use was agreed with foreman's coordinator before the build.

Tickets: docket-uba.10

## Evidence

- Before the fix, the focused tests failed for the leaked slot, question and send-back notices. They now pass, and the approval notice is covered too.
- Recorded conversations in `crates/docket-cli/tests/fixtures/connect.conversations`: set aside, owner send-back, automatic send-back and a written Design answer. Each test kills `docket connect` before delivery or acknowledgement, then checks the replayed frame is identical, nothing is lost or delivered twice, and acknowledging it clears the wait without permitting a merge. `cargo test -p docket-cli --no-default-features --test connect`: 31 passed.
- Design: a pictured proposal still blocks without evidence. Reopening the text question restores the Design check. Wording alone leaves the merge receipt missing.
- Scratch checks used real docket processes and window input, a recording Herdr coordinator and a foreman protocol peer. No installed foreman or live board was used.
- Builder suites: `docket-core` 737, headless `docket-cli` 667, `docket-window` 1,146, `docket-wire` 6. Workspace Clippy with `-D warnings`, the format check and `docket check` pass.
- `scripts/gate.sh` passes in full at the head with an empty private `XDG_DATA_HOME`.

Nothing to try by hand: the change is in what foreman and coordinators are told, covered by the recorded conversations.

## Merge Danger

**Door:** two-way.

Any current owner-written text answer on a Design ticket with no pictured proposal satisfies the pull-time Design check, not only one about wording. Approve is still needed to merge.

**Blast Radius:** foreman runs and coordinator notices. Coordinator-run builds keep their notices. `feat/docket-uba.7-board-only` will conflict in `connect/actions.rs` and needs these three connect cases ported to its board-only helper.

🤖 Generated with [Claude Code](https://claude.com/claude-code)
