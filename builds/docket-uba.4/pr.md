## Summary

Review and close-out now show on a build's saved card, and a merge alone no longer unblocks dependent tickets when an install or release is still needed. The merge guard's verdict, its exact-commit check and the project rules are unchanged. The board stays off, and Home, Triage and Backlog are unchanged.

```text
PR waiting for Approve at the current head  → Blocked, with the PR link
Approve lands for that head                 → Ready
new unapproved commit                       → Blocked again
docket pull record-gate … fail              → Blocked with the failed check (merge verdict unchanged)
verified merge seen by docket pull show     → Review (stays there)
install or release can't go ahead yet       → existing docket hold → Blocked; release → Review
docket close <ticket> --reason …            → Done; dependents whose last blocker is finished clear
foreman merged finish, nothing else needed  → closes at merge, as before
foreman merged finish, install/release due  → slot freed, ticket open, held on the merged PR URL, card in Review
```

Six new events (PullWait, PullReady, PullMerged, CloseOutWait, ResumeCloseOut, FinishCloseOut) go through the same `column::step` table, and each one that involves a PR saves its link on the move. Reading a merged PR again clears ordinary approval holds, but not foreman's close-out hold. There's no new release runner: the coordinator checks any release and confirms it with `docket close`. `docs/coordinator.md` describes the close-out step.

Tickets: docket-uba.4

## Try it

Nothing to see in the window: the board is still off. In the worktree:

```sh
cargo +1.101.0 test --locked -p docket-cli --no-default-features --test receipt a_scheduled_pull_waits_for_the_current_head_and_close_out
cargo +1.101.0 test --locked -p docket-cli --no-default-features --test connect foreman_hands_off_a_required_install_without_closing_or_holding_the_slot
```

## Evidence

- Before the change, the receipt test failed with an unapproved card still In progress instead of Blocked. The foreman close-out test failed with a scope hold (`Rescope`) instead of a hold on the merged PR. Both pass now.
- At head d49561cc on Rust 1.101.0, these pass:
  - formatting and clippy with warnings denied;
  - the no-desktop build;
  - 125 focused tests (connect, receipt, steps);
  - `docket check`, `cargo deny --locked check`, lint floor, text guard, and the script and Mac tests.
- The workspace test step has one failure, main's `owner_unfixable_picture_offers_send_back`. It fails the same way on a clean copy of main, run with a fresh empty data folder.

## Merge Danger

**Door:** two-way. Saved moves are plain records, and the board that reads them is off.

**Blast Radius:** medium. It changes when dependent tickets unblock: at close-out rather than at merge, wherever an install or release is still required.

🤖 Generated with [Claude Code](https://claude.com/claude-code)
