# docket-nwi.23 — A stopped build uses its grant

## What changed

A new build or design round uses its grant when Docket sees a live terminal labelled with its ticket, whatever the turn state. A terminal first seen stopped records `started` and `freed` in the same read. It does not lapse, pause its project, or occupy a running slot. Scratch and issue-chat terminals do not qualify. With no eligible terminal, the 10-minute lapse and project pause still apply.

`Snapshot::builds` and the running count are unchanged: explicit `done`, `idle`, `blocked` and `error` turns do not occupy running slots; absent status still maps to `Building`. Finishing jobs still require a working turn, as agreed with the coordinator. Otherwise an existing done terminal would use a finishing grant before the round was sent. `--self` handling is unchanged.

## Evidence

- RED: `timeout 600 nice -n 19 env CARGO_BUILD_JOBS=3 RUST_TEST_THREADS=3 /usr/sbin/mise exec -- cargo test -p docket-cli --no-default-features --locked --test slots a_new_build_seen_done_uses_its_grant_without_holding_the_slot` failed as expected. The real `capacity --json` path with a fake Herdr returned history `["startable", "waiting", "granted"]` instead of ending with `"started", "freed"`.
- GREEN: `timeout 600 nice -n 19 env CARGO_BUILD_JOBS=3 RUST_TEST_THREADS=3 /usr/sbin/mise exec -- cargo test -p docket-cli --no-default-features -p docket-core --locked --test slots --test slot_lifecycle --test slot_history` passed 72 tests (29 CLI, 23 history, 3 lifecycle, 17 rank). The stopped build had zero running slots and its project got the next grant on the same read. No-terminal, issue-chat and scratch fixtures lapsed; the no-terminal fixture stayed paused until its coordinator read. A design round used its grant at the expiry read and did not duplicate events after replay. Normal absent → working produced one granted start and no ungranted warning. The existing fix-round grant stayed valid until its turn worked.
- `docket check` returned `valid: true`, no errors. Its warnings named unrelated tickets. `git diff --check` passed. No manual window or live Herdr check was needed: the CLI tests ran a real Docket subprocess with an isolated Herdr recorder.

## Review notes

### Standards

Ready. `slots/lifecycle.rs` declares the `Granted → Stopped` transition and refuses the new event elsewhere; the matrix and diagram match. The reader applies the existing effects. Fixed the gate's two standards findings: an empty assertion without diagnostics and untyped JSON in the fake Herdr (now serializes typed records). No open Standards findings.

### Spec

Ready. `slots/reading.rs` checks live-label evidence before lapse or release for new/design grants only. The CLI cases cover the ticket's done/no-terminal/exclusion fixtures and the agreed normal-launch and finishing-job behavior. No open findings within the approved scope. No UI, ranking policy or running-count changes.

### Risk

Ready within the agreed scope. The safety fact is that a stopped terminal can consume a grant without entering the running total. Proof level 4: the CLI asserts `running: 0`, no ungranted warning, and the next grant for the same project; the history replay test proves no duplicate start/free on the next read. No new persisted event types, JSON fields or locking paths. A stopped start's timestamp is the reader's observation time, as for a working start.

## Follow-ups outside this ticket

- A finishing round that starts and ends between reads can still lapse. Its pre-existing terminal is not enough to show the round ran.
- A launch that explicitly reports `idle` before its first working turn consumes and frees the grant while idle. If it later works without a new grant, it can be reported as ungranted. The normal Pi path with absent status then working is covered and does not warn.

## Commits and final gate

Commits: `3c9863cd`, `7134ed61`, `c43facb4`. Passing HEAD: `c43facb4d888e92621a4499a840295503f669d80`. Integration tip `793ad20291e89ba9098e58b966c2a83f140f1ef5` was fetched; the merge was already up to date and the remote still matched after the gate.

From `~/dev/utils/docket`:

```sh
timeout 3600 python3 ~/.agents/skills/dispatch/scripts/closeout.py gate docket-nwi.23 --gate 'nice -n 19 env CARGO_BUILD_JOBS=3 RUST_TEST_THREADS=3 scripts/gate.sh'
```

Exact gate list recorded in `builds/docket-nwi.23/gates.json`: `nice -n 19 env CARGO_BUILD_JOBS=3 RUST_TEST_THREADS=3 scripts/gate.sh` (exit 0). The two script paths in the brief have identical contents. The runner printed `check_gate docket-nwi.23: ok` and `gates feat/docket-nwi.23-idle-grant: ok`. The two earlier Clippy failures are in `gate-fail-1.log` and `gate-fail-2.log`; both were corrected before the passing run.

Command terminals (all exited): `t37k`, `t37r`, `t37s`, `t37w`, `t37z`, `t381`. No child agents or scratch windows started. No push, PR, merge into integration, or ticket status change.
