## Summary

A build's card now moves on the saved board when the build starts, waits, retries or hands off, whether foreman or a coordinator runs it. Only cards already in Ready, In progress, Blocked or Review move: Backlog and Done cards are never touched, so nothing leaves Backlog without the owner. The board itself stays off, and Home, Triage and Backlog are unchanged (the owner's answer to docket-q-bd920aa247767c90).

```text
foreman: first accepted progress        → In progress
foreman: question asked                 → Blocked; answer acknowledged → Ready → In progress
foreman: merge ask for the open PR head → Review
coordinator: journaled terminal start   → In progress   (a grant or bare redeem leaves it Ready)
coordinator: launch-failed with reason  → Blocked, showing that reason
coordinator: launch-failed, no reason   → stays Ready for retry
coordinator: docket hold <id>           → Blocked with a plain reason; a pull hold → Review
coordinator: docket release <id>        → Ready, for the next start (also clears an ended foreman failure, never a live foreman question)
fix round started from Review           → In progress; fix queued for a slot → Ready
replayed frame or repeated slot action  → no second move, no second run
```

Each move goes through the existing `column::step` table and `Repository::move_column`, and is skipped when it is older than the card's last move. A failed board save prints a warning and never blocks the start, hold or release itself. Approval waits and close-out stay in docket-uba.4.

Tickets: docket-uba.3

## Try it

Nothing to see in the window: the board is still off. In the worktree, run `cargo +1.101.0 test -p docket-cli --no-default-features --locked --test connect`. The reconnect test checks Ready → In progress → Blocked → In progress, and the pull tests check Review and the coordinator's fix retry.

## Evidence

- Foreman and coordinator pickup tests failed with the card still in Ready before the change, and pass after it. The test for clearing a foreman failure failed with the card still Blocked before its fix, and passes after it.
- On the branch merged with main 793404a4, these pass: 26 connection tests, 128 slot tests, four slot-lock tests, the full capacity check, the no-desktop build, formatting, `docket check`, and the lint, text, Python and mac checks.
- Clippy on Rust 1.101.0 gives the same eight findings as main (docket-cc1). `cargo deny` fails only on main's RUSTSEC-2026-0740 and -0741 (docket-pec). The workspace run's only failure is main's known `owner_unfixable_picture_offers_send_back`.

## Merge Danger

**Door:** two-way. Saved moves are plain records beside each ticket, and the board that reads them is off.

**Blast Radius:** medium. This is the start, hold and release path for every build; a board save that fails only warns.

🤖 Generated with [Claude Code](https://claude.com/claude-code)
