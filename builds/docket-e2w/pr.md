## Summary

New command: `docket connect end <ticket> --reason <text>`. When foreman is disconnected, the owner chat or a coordinator can end a foreman run that was left open, and then build the ticket by hand.

```text
docket connect end <ticket> --reason <text>
  refuse unless run from a live owner-chat, coordinator or global-coordinator Herdr terminal
  take the connect lock          # refuses while foreman is connected
  ledger: run → ended, recording who, when and why; drop its pending messages
slot read
  an ended run counts as a hand-off: `slot ask <ticket> fix_round` is accepted
  the old Go covers only finishing work, so reconnecting foreman neither replays the run nor starts it again
```

It leaves the ticket, its Go, holds and questions alone, and it doesn't stop workers. `docs/specs/foreman.md` describes the command.

Tickets: docket-e2w

The ticket came from the second foreman trial (2026-12-29), which left two runs open: fm-i8x and docket-b0g. This build used test data only. Neither real run has been ended.

## Try it

From the docket checkout, in an owner-chat or coordinator Herdr terminal and with foreman disconnected, run `docket connect end docket-b0g --reason 'Taken over by the coordinator after the second trial'`. It prints `Ended run-… for docket-b0g.` Then `docket slot ask docket-b0g fix_round` is accepted, where today it refuses with "already running".

## Evidence

- Before the fix, `slot ask <ticket> fix_round` refused with `already running` on an open, disconnected run.
- 24 connect tests pass after the merge with main, including: refused while connected, the ended run's saved record, the fix-round ask accepted afterwards, and reconnecting without a replay.
- Workspace tests: 2,807 passed, 1 failed. The failure is `owner_unfixable_picture_offers_send_back`, which fails the same way on main when the data folder is empty.
- After #693 merged, the coordinator merged main (00890f8e). The one conflict was the list of command names in main.rs: both `column preview` and `connect end` are kept. `cargo test -p docket-cli -p docket-core` on the merged head, with a private data folder: 1,480 passed, 0 failed.
- Clippy shows only main's known Rust 1.101 findings, which docket-cc1 fixes. The later gate steps pass: no-desktop build, cargo-deny, lint floor, text guard and both script suites. `docket check` passes.

## Merge Danger

**Door:** two-way. A new command and one new run state in the connect ledger.

**Blast Radius:** small. Only foreman runs that someone ends on purpose; a connected foreman's runs behave as before.

🤖 Generated with [Claude Code](https://claude.com/claude-code)
