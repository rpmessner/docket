## Summary

Tickets: docket-nwi.68

Commit: `7325626c298f9392645dd1e3fb983c8e87e166cd`. Base: `5147a8d6492cb21d91028c12e933b669b0d3845c`.

## What changed

When docket finds that a ticket can start a design round, its stale `new` job leaves the queue. The same capacity read puts the ticket back in line as `design_round`, using the existing Go timestamp and ranking rules. If a `new` grant was still unused, docket refuses its old ID and can issue a fresh `design_round` grant. A redeemed launch keeps its reservation until it starts or fails. No changes to the launcher, labels, holds, or slot limit.

The original docket-nwi.66 case 3 lapse happened because `docket-p9m.23` lacked its design label. Docket issued the grant at 23:31:29 UTC, before the recorded preparation at 23:31:40. This fix covers the phase after the label and Visual change answer were corrected. It does not infer design work from the prepared brief or change how docket treats unlabeled tickets.

`crates/docket-core/src/slots/reading.rs` and `crates/docket-cli/tests/slots.rs` also changed on docket-nwi.67. Check both when integrating the two branches.

## Evidence

The tests drive scratch repos through the real `docket ready`, `docket capacity`, and `docket slot` CLI. The case 3 fixture replays the ticket's journal events through the pause-clearing read against the corrected design ticket. It does not replay the entire live machine journal.

- Red: `nice -n 19 env CARGO_BUILD_JOBS=3 RUST_TEST_THREADS=3 /usr/sbin/mise exec -- cargo test -p docket-cli --no-default-features --locked --test slots design` exited 101 on the base code. All three new tests returned `new` where they expected `design_round`. Log: `/var/tmp/docket-nwi.68-red-all.log`.
- Green: the same command without the `design` filter passed all 121 slot CLI tests. It covered the waiting job, the unused grant's refused redemption, the redeemed launch's unchanged reservation, and the post-lapse replay. The plain-build and after-pick controls still get `new` and `after_pick`, respectively. Log: `/var/tmp/docket-nwi.68-focused-final.log`.
- `docket check` in the main checkout returned `valid: true` with no errors. It listed existing ticket warnings.

## Merge Danger

**Door:** two-way

**Blast Radius:** small

Only a stale, unstarted `new` job changes to `design_round`. A launch that has already redeemed its grant keeps its slot, and the old grant ID can't redeem. It shares `slots/reading.rs` and `tests/slots.rs` with docket-nwi.67.

Nothing to try by hand: the change shows only in which job kind docket grants.

🤖 Generated with [Claude Code](https://claude.com/claude-code)
