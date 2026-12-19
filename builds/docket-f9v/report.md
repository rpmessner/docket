# docket-f9v report: coordinator takeover reads as its own build

Status: complete. Final gate passed at HEAD `2433829e`.

## Summary

- A coordinator that takes over a ticket after its build terminal is gone now records that in the build loop. While that coordinator terminal is live, `docket check`, `ready`, `stalled` and the window treat the ticket as the coordinator's own build ("Building"), not "claimed, nothing running" and not a needs-you mark.
- A real stale claim is unchanged: no build, no takeover line (or a takeover whose coordinator terminal is gone) still reports "claimed, nothing running".
- New command: `docket doc takeover <ticket-id>`, run from the live coordinator terminal.
- Coordinator's decisions applied: Q1 takeover line (not holds/PRs), Q2 show as Building, Q3 no record means stays stale.

## Line format (for the dispatch skill)

Append one line to `builds/<ticket-id>/loop.md` in the main checkout, after the existing fields:

```
- Taken over: 2026-12-18T10:00:00Z by coordinator t2j6
```

- Time: RFC 3339 (UTC, `Z`). Fractional seconds are accepted; `docket doc takeover` writes nanoseconds.
- Terminal: the coordinator's own address (`t` plus lowercase letters or digits).
- At most one such line. The loop must already exist and be valid (a build loop). A missing loop is not taken over.
- Preferred writer: `docket doc takeover <ticket-id>` run with `HC_TERMINAL_ID` set to the live coordinator terminal. It refuses unless that terminal is live with `role=coordinator`, the ticket is `in_progress`, and no takeover exists.

## Changes (commits)

| SHA | Subject |
| --- | --- |
| `b9996796` | fix(docket-f9v): read a coordinator takeover line in build loops |
| `b74df2df` | feat(docket-f9v): add docket doc takeover |
| `2433829e` | chore(docket-f9v): satisfy workspace lints for takeover |

Files: `crates/docket-core/src/doc/loop_record.rs` (parse `Taken over`, `takeover` field in `doc show --json`), `crates/docket-core/src/doc.rs` (re-export), `crates/docket-core/src/herdr.rs` (self-build lookup falls back to takeover; `Snapshot::is_live_coordinator`), `crates/docket-cli/src/doc.rs` + `main.rs` + `catalog.rs` (command), tests in `crates/docket-core/src/doc/loop_record/tests.rs`, `crates/docket-cli/tests/graph.rs`, `crates/docket-cli/src/args/tests.rs`, and `docs/loop-json.md`.

## Evidence

- Reproduced first (failing test first): `coordinator_takeover_is_building_while_coordinator_is_live` failed at the post-takeover check assertion with `x-a.1: claimed, nothing running` while the build-authored loop had a dead terminal (`t9`) and a live coordinator `t2j6`. Passes after the change.
- Covered by the same test: after the takeover line, `check` has no claimed warning, `ready --unmarked` shows no stale claim, `graph` node state is `building`, `stalled` accounts it as `building` with terminal `t2j6`; with the coordinator gone it reports stale again.
- `doc_takeover_writes_the_line_only_from_a_live_coordinator`: refused with no `HC_TERMINAL_ID`, from a non-coordinator live terminal, for an open ticket, and a second time; accepted from the live coordinator; `doc show loop --json` returns `takeover`.
- Core parse test `taken_over_line_names_the_coordinator_and_rejects_bad_lines`: bad time, missing `by coordinator`, bad address, duplicate all refused.
- Real binary, scratch repo `/tmp/f9v-scratch/repo`, fake hc: `HC_TERMINAL_ID=t2j6 docket doc takeover x-1` printed `Took over x-1`, appended the line, `doc show loop x-1 --json` gave `"takeover":{"at":"…","coordinator":"t2j6"}`, and `check` no longer reported `x-1`. `HC_TERMINAL_ID=t9 docket doc takeover x-1` refused (rc 2).
- Full CLI and core test suites pass (`cargo test -p docket-cli -p docket-core --no-default-features --locked`). Clippy clean on both crates with all targets.

Final gate (run under the shared lock from the main checkout):

```
flock /tmp/claude-1000/s/154433767668/scratchpad/gate.lock timeout 3600 python3 ~/.agents/skills/dispatch/scripts/closeout.py gate docket-f9v --gate 'nice -n 19 env CARGO_BUILD_JOBS=3 RUST_TEST_THREADS=3 scripts/gate.sh'
```

Output: `check_gate docket-f9v: ok`, `gates fix/docket-f9v-coordinator-claim: ok`, rc=0. (The first gate run failed on clippy `format_push_string`, `too_many_lines` and the disallowed `Result::ok`/`serde_json::Value`/`from_utf8_lossy` in my code; fixed in `2433829e`, gate rerun passed.)

## Review notes

Standards: formatting clean; lint table respected (no `#[allow]`); new code follows the loop-record parsing style (`consume` branch, helper for the new line). Helper `takeover()` split out to keep `consume` under the line limit.

Spec: matches the coordinator's rule and Q2/Q3 answers. The label "Building" for a takeover comes from the existing self-build path, so it also drops such a ticket from `ready --go` (decided in Q2).

Risk:
- Wire format: `docket doc show loop --json` gains an additive `takeover` object (`{at, coordinator}`, or null/absent). Documented in `docs/loop-json.md`.
- Trust: `HC_TERMINAL_ID` identifies the coordinator the same way other CLI writes do. Any live coordinator terminal can take over any in-progress ticket with a loop. Same trust model as the rest of the CLI; noted, not changed.
- Concurrency: `take_over` reads then atomically replaces `loop.md` (temp file + rename), with no lock against another writer. The duplicate check makes a double takeover from two terminals unlikely but not impossible. Open, low.
- Persistence: a takeover whose coordinator terminal later dies reverts to stale. This is the intended behaviour, not a bug.

Findings fixed: all Critical and Important items (lint failures listed above). Open: the two low risks above.

## Try it

Not user-facing in the browser: no preview server, no walkthrough (Browser checks: None). The visible change is the wording/state for a takeover ticket ("Building" instead of "claimed, nothing running"); covered by the graph/stalled tests above.

## Remaining work

1. Coordinator: ask the skills coordinator to have `dispatch` write the `Taken over` line (or call `docket doc takeover`) at close-out when it takes over a dead build.
2. Coordinator: publish the branch when satisfied (not done here; no push, no PR).
3. Discovered (not created as tickets, per brief): `take_over` read-modify-write has no lock against another writer (low).
