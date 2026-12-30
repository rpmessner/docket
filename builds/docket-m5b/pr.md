## Summary

When foreman holds a ticket's run, only foreman is told to start it and to merge it. The coordinator no longer gets the same "Slot granted" and "[docket pull] Approved" messages for that ticket, so the work can't be started or merged twice. Found in the first real foreman trial (fm-2hj, finding 2).

**Cause**

- **Slot notice:** two readers raced. The slot reader skipped only grants it had offered to foreman in the same read. A window or `docket capacity` read could grant and notify the coordinator first, and then foreman would be offered the same grant.
- **Approval:** the sender pasted to the coordinator without checking the run ledger.

```text
new grant
  foreman connected and can use it → ranked and offered to foreman together
      accepted  → foreman gets `start`; no "Slot granted" to the coordinator
      declined  → slot released; coordinator told the run holds no slot
      disconnect before first `progress` → coordinator warned; offer kept open
  otherwise → coordinator gets "Slot granted" as today

Approve (receipt for the reviewed commit is saved as before)
  foreman holds the ticket → only foreman, as the answer to its pinned `merge` ask
  otherwise                → coordinator gets "[docket pull] Approved" as today
```

**What foreman receives:** the same messages as before (`start`, and the answer to its pinned `merge` ask), so foreman needs no change. What changes is that the coordinator stops getting duplicates, and gets the two warnings. `docs/specs/foreman.md` now records who gets which notice.

Tickets: docket-m5b

## Try it

In the second foreman trial, give a ticket Go with foreman connected. Foreman gets the offer, and the coordinator gets no "Slot granted" for that ticket. Approve its pull request: foreman gets the pinned answer, and the coordinator gets no "[docket pull] Approved". Without foreman, the coordinator gets both notices as before.

## Evidence

Nothing visible changes, so there are no pictures.

New tests in `docket-cli/tests/connect/session.rs` and `docket-window/src/input_tests/wake/scoped.rs` cover:

- the slot notice and the approval, with foreman holding the run and with no foreman;
- foreman disconnecting before its first `progress`: the coordinator is warned and the offer stays open;
- foreman declining: the slot is released and the coordinator is warned.

The slot race and the approval duplicate both reproduced before the fix. These were tested with scratch repos and a stand-in that records Herdr messages, not against the live foreman service. The second trial is that check.

`scripts/gate.sh` on Rust 1.101.0 stops at Clippy with main's known findings (fixed separately by docket-cc1). A comparison against main found no new diagnostics. The later steps passed:

- the no-desktop build;
- all 2,809 workspace tests;
- `cargo deny`, the lint and text guards, and both Python suites;
- `docket check`.

After moving to main 0a6194a4, the 54 approval tests and the epic confirmation test passed.

## Merge Danger

**Door:** two-way. Routing only. Messages and receipts keep their format.

**Blast Radius:** medium. It changes who receives slot and approval notices while foreman is connected. With no foreman connected, behaviour is unchanged.

🤖 Generated with [Claude Code](https://claude.com/claude-code)
