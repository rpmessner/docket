# docket-nwi.68 build report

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

## Review notes

### Standards

Ready. No Critical, Important, or Minor findings. The change uses the existing `Left` and `BecomesStartable` lifecycle transitions. It adds no state, wire fields, or lint exceptions.

### Spec

Ready. No findings. The fix uses docket's design classification and only replaces a stale `new` job when the design round can join. The CLI checks cover missing pictures, plain builds, and work after a pick. Unlabeled preparations remain out of scope by decision. No UI change or browser check.

### Risk

Ready. No open findings. The key safety check is that a grant replacement does not take an active launch's slot or allow the old grant to redeem. The CLI tests prove both against the built binary (proof level 4). The case 3 replay keeps the original lapse, adds one corrected grant, and sees the same corrected grant ID on the next read. The exhaustive collision model checks existing claim and redemption rules. It does not model a design correction; the CLI regressions cover that behavior.

## Final gates

Both recorded commands exited 0 at `7325626c298f9392645dd1e3fb983c8e87e166cd`, in this order:

1. `nice -n 19 env CARGO_BUILD_JOBS=3 RUST_TEST_THREADS=3 scripts/gate.sh`
2. `timeout 900 env CARGO_BUILD_JOBS=3 RUST_TEST_THREADS=3 bash .agents/skills/verify-slots/verify-slots.sh`

`closeout.py gate` returned `gates fix/docket-nwi.68-design-grants: ok`. Receipt: `~/dev/utils/docket/builds/docket-nwi.68/gates.json`. The workspace gate passed format, Clippy, no-desktop build, workspace tests, dependency checks, lint floor, text guard, and both script suites. Gate log: `/var/tmp/docket-nwi.68-gate.log`.

Additional check at the same HEAD: `timeout 900 env CARGO_BUILD_JOBS=3 RUST_TEST_THREADS=3 bash .agents/skills/verify-collisions/verify-collisions.sh` exited 0, 15 passed. Log: `/var/tmp/docket-nwi.68-collisions.log`.

No remaining build work. No test-agent sessions or previews were started. Finished command terminals: `t9qk`, `t9qt`, `t9r0`, `t9r1`, `t9r2`, `t9r3`, `t9r5`, `t9r7`, `t9th`.
