# docket-nwi.24: Match grants to terminal turns

## What changed

- A fix-round grant saves the stopped terminal's address, creation time and turn. If the same terminal is still labelled for the ticket and its turn advanced, Docket records `started` and `freed` even if it never saw `working`. The grant does not lapse or pause the project.
- A new launch first seen idle at turn zero still uses its grant and frees the slot. The first working turn on that same terminal is a continuation, not an ungranted start or a second Go → start sample. Later turns still need their own grant.
- Running counts, design rounds, other finishing jobs and `--self` are unchanged. No UI changes.

## Evidence

- Installed Herdr 0.1.23: `hc schema` describes `terminal.get.turn` as “Goes up each time the status leaves `working`.” `hc get "$HC_TERMINAL_ID" --json` confirmed integer `created_ms` and `turn` fields on a real Pi terminal. A higher turn on the same terminal lifetime proves a turn ran since the stopped baseline. A reused address, missing turn data, or multiple terminals for one ticket cannot supply that proof.
- RED (t38r): `a_fix_round_ended_between_reads_uses_its_grant` showed `startable, waiting, granted, lapsed` instead of `startable, waiting, granted, started, freed` through `docket capacity --json`. RED (t38w): `an_idle_launch_keeps_its_grant_for_its_first_working_turn` produced `Started without a slot grant` when the idle terminal first worked. Both ran under `timeout 600 nice -n 19 env CARGO_BUILD_JOBS=3 RUST_TEST_THREADS=3 /usr/sbin/mise exec -- cargo test -p docket-cli --no-default-features --locked --test slots <test>`.
- GREEN (t39d): `timeout 600 nice -n 19 env CARGO_BUILD_JOBS=3 RUST_TEST_THREADS=3 /usr/sbin/mise exec -- cargo test -p docket-cli --no-default-features -p docket-core --locked --lib --test slots --test slot_history --test slot_lifecycle` passed 268 tests. CLI fixtures verify no lapse, zero running for the stopped round, the next grant for the same project, replay without a warning or duplicate continuation, a warning for a later ungranted turn, and refusal to match a reused terminal address. The report test verifies one Go → start sample and that the continuation occupies the slot in the historical totals.
- `docket check --json` in the main checkout returned `valid: true`, no errors, and unrelated warnings. `git diff --check 793ad202...HEAD` passed. The two end-to-end cases use the real CLI against a fake Herdr; they were not repeated on live agents. No browser check was requested.

## Review notes

### Standards

Ready. Reviewed `793ad202...HEAD`, with the ticket delta isolated as `c43facb4...HEAD`. The `state-machine-skeleton` principle put the continuation in `slots/lifecycle.rs` and its matrix/diagram. The reader supplies evidence and applies effects outside `step`. `boundary-discipline` kept Herdr's status interpretation in `herdr.rs`. Focused Clippy found excess boolean flags and a wildcard over job kinds; replaced them with `TurnEvidence` and exhaustive arms. No open findings.

### Spec

Ready. The CLI fixtures reproduce and clear both ticket failures. Design rounds and running counts still use the existing snapshot rules. Resumes, step-ups, after-pick grants and UI behavior were outside this change. No open findings.

### Risk

Ready. Safety fact (proof level 4): a turn advance at a reused address cannot stand in for the grant's terminal, and the idle launch continuation does not cover a later turn. The CLI fixtures check both. History still uses the existing events; optional `terminal_turn` and `continued` fields leave older lines readable. A grant already logged without turn evidence cannot prove a missed round retroactively. Old readers can replay the event names but do not understand continuation accounting. No new lock or write path.

## Commits and final gate

- docket-nwi.24: `bf9af5ef06abae429b4d58169a75b48c264e0026`.
- Inherited from docket-nwi.23 / #426 as directed: `3c9863cd`, `7134ed61`, `c43facb4`.
- Fetched and merged the integration tip `793ad20291e89ba9098e58b966c2a83f140f1ef5` (already up to date). The remote still had that tip after the gate. Re-merge it and re-gate once #426 lands, before publication.

From `~/dev/utils/docket`:

```sh
timeout 3600 python3 ~/.agents/skills/dispatch/scripts/closeout.py gate docket-nwi.24 --gate 'nice -n 19 env CARGO_BUILD_JOBS=3 RUST_TEST_THREADS=3 scripts/gate.sh'
```

Exact command list recorded in `builds/docket-nwi.24/gates.json`: `nice -n 19 env CARGO_BUILD_JOBS=3 RUST_TEST_THREADS=3 scripts/gate.sh` (exit 0 at `bf9af5ef06abae429b4d58169a75b48c264e0026`). The two closeout script paths in the brief have identical contents. Final output:

```text
check_gate docket-nwi.24: ok
gates feat/docket-nwi.24-round-grants: ok
```

Command terminals (all exited): `t38p`, `t38r`, `t38t`, `t38w`, `t38y`, `t393`, `t398`, `t39b`, `t39d`, `t39g`. No child agents, preview or scratch window. No push, PR, integration merge or ticket status change.
