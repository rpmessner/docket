# docket-nwi.37 build report

## What changed

A stopped `new` or `design_round` job rejoins as its original kind on the next read after `freed` if the ticket is startable, its terminal is gone, and docket can confirm there is no report. A live terminal, an unreadable report directory, or an existing report keeps it out. An explicit owner rejection can still start a new design round. Finishing jobs and `--self` still require explicit action. No window code changed.

`docket capacity --json` now counts approved tickets with a ranked waiting entry under `excluded.waiting_for_slot`. `excluded.unclaimed` counts approved unclaimed tickets outside the ranked line that have no live grant. For example, with one eligible ticket and the global limit unset, `waiting` is empty and the two counts are `{"waiting_for_slot":0,"unclaimed":1}`. Set a total and fill the slot, and that same ticket appears in `waiting` with counts `{"waiting_for_slot":1,"unclaimed":0}`. Grants still appear in `next`, not in either count. This is a JSON consumer change for docket-nwi.35.

Ordinary starts have no per-attempt report baseline. Any earlier numbered report suppresses the automatic retry, even if this attempt never reported. The explicit finishing and rejected-design paths are unchanged in that respect.

## Evidence

- The CLI fixture reproduced `startable, waiting, granted, started, freed` on the brief's base. The new start disappeared from `capacity.waiting`; the fixture failed with `waiting: []`. Separate red checks showed a reported design regranted without a question and `waiting_for_slot: 1` with an empty queue.
- The merged CLI run passed 28 binary unit tests, 66 slot tests, and 33 Stalled tests. The slot fixtures cover both job kinds, `ready --go` returning `waiting_for_slot`, a fresh grant after a slot opens, a reported round staying out, and owner rejection letting a new design round start. The enforced test grants the retry a new admission ID while an overlapping rival stays collision-blocked. The five `docket-xg4.44` window `stalled_display` tests also passed in the focused run.
- `verify-slots` ran against the changed lifecycle before the merge. I used the archived test sources from `wip/docket-nwi.15-slot-model` as a temporary overlay, without merging that branch. The nine searches explored 893,872 states and 7,928,099 steps, with 299,001 projection merges audited. They cover one or two slots, up to three tickets, competing readers, holds, parking, terminal opens and closes, the lapse clock, and finishing and self actions. The new retry states changed the pins. With only the counts updated in the scratch copy, all ten assertions passed, including the two known-gap checks. The archived slot-lock binary tests passed 2/2. No temporary wrapper or pin changes were committed.
- Before merging the updated base, `timeout 900 bash .agents/skills/verify-collisions/verify-collisions.sh` passed all eight tests. The largest search explored 424,481 states. The merged workspace gate ran the updated model's default bound; I did not rerun its opt-in exhaustive bounds after the merge. The CLI test above exercises the stopped retry that the original bounded collision fixture did not reopen.
- `docket check` found no validation errors. The working tree is clean.

## Review notes

### Standards

The lifecycle table owns `Stopped + BecomesStartable`; the reader supplies the evidence and the ranker grants the slot. The expected transition, matrix, and Mermaid diagram agree. Fixed the Clippy findings in the CLI fixtures and rank input. No open finding.

### Spec

The read that sees a terminal disappear frees the slot. A later read can rejoin the stopped job, so a ticket already waiting can take the slot on the freeing read. The first full gate exposed a CLI Stalled test that reused history across unrelated terminal-state cases and expected no retry. Each case now has its own history; the new slot fixtures test the transition across consecutive reads. No open finding within scope. The older-report limit above is a possible follow-up, not a done criterion.

### Risk

The changes reuse the existing wait-history events under the machine lock. The capacity search checks that granted work stays within the total, and the real CLI collision fixture checks a regrant and retained exclusion together. The merge with docket-nwi.30 keeps the journal-derived report needs cached by revision, but reads report rounds fresh for eligible stopped starts. Exact JSON expectations now include the added `unclaimed` key. No unresolved merge or runtime failure found.

## Commits and final gate

- `c8b734e1` Requeue stopped initial builds with no report
- `9a6a5d77` Pin the stopped job requeue transition
- `7eb68091` Isolate CLI terminal status cases from retry history
- `b8e520de` Merge `origin/main` at `7db0b7b17d5e899adfb210d94a813d7c285d6ae9`

From `~/dev/utils/docket`:

```sh
timeout 3600 python3 ~/.agents/skills/dispatch/scripts/closeout.py gate docket-nwi.37 --gate-timeout 3300 --gate 'nice -n 19 env CARGO_BUILD_JOBS=3 RUST_TEST_THREADS=3 scripts/gate.sh'
```

The recorded command list contains one command: `nice -n 19 env CARGO_BUILD_JOBS=3 RUST_TEST_THREADS=3 scripts/gate.sh`. `gates.json` records exit 0 on `b8e520decedf72474767e748f16d1d8e0c04f673`. Herdr `t6gv` printed:

```text
check_gate docket-nwi.37: ok
gates fix/docket-nwi.37-stopped-rejoin: ok
```

The prior gate's forge-boundary failure in unchanged base code cleared after merging main, which includes PR #506. No scratch agent sessions or windows were started. The gate and test command terminals exited.
