## Summary

Tickets: docket-nwi.52

A fresh build that reports idle on turn zero no longer frees its slot, so two builds can't hold one slot.

A terminal that proves a redeemed launch but has no agent status on turn zero now enters the existing `Starting` state, not `Running`. The reader records the terminal identity and keeps the same slot when that turn reports idle. A later `Working` report for the same turn continues the launch without an ungranted warning. When the raw terminal count already includes the no-status terminal, slot accounting does not count its startup reservation again. A build observed working still frees the slot when it goes idle. The coordinator approved a read-only `initial_unreported_turn` accessor in `crates/docket-core/src/herdr.rs`; it does not change Herdr build classification. All policy stays in `slots/`.

## Evidence

- **Red (`t7fb`):** After flipping expectations, `bare_then_idle_keeps_a_redeemed_slot` found the nine-step overflow: idle logged `Freed`, the reader granted the only slot to Skills, and Docket then started working on the same turn. `startup_idle_keeps_the_redeemed_slot` failed through the real CLI because the idle read granted Pear the only slot.
- **Green:** Both tests pass. `idle_after_working_frees_the_slot` passed before and after the fix. `only_turn_zero_without_status_is_initial_unreported_evidence` passed through `Snapshot::live_build_turns`, including negative cases for a later turn and reported idle, working and unknown statuses.
- The full capacity verifier covered 76,332 states, 497,712 transitions and 16,854 projection audits over five searches, plus four CLI tests. The new two-slot startup case also caught a seeded double count (`free is 0, expected 1`, `t7gb`). The three existing seeds still fail as intended: omitted grant (`t7g4`), omitted launch (`t7g8`), and accepted stale ID (`t7g9`). All four mutations were restored.
- Focused Clippy, 96 CLI slot tests, 26 history tests and 14 exhaustive collision tests passed (`t7gk`, `t7gy`). The collision run preceded restoration of the existing public lifecycle event/effect names; focused checks ran again after that restoration. `docket check` was valid with existing warnings.

## Merge Danger

**Door:** two-way

Slot accounting is shared by every repo's builds. The change adds no journal fields or line types; it routes one startup observation into the existing Starting state.

**Blast Radius:** slots

Readers built before this change still use the old startup rule until they're updated.

🤖 Generated with [Claude Code](https://claude.com/claude-code)
