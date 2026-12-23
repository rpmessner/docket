# Build report: docket-nwi.44

## What changed

`docket hold ID --waits-on until:<UTC RFC 3339>` records a coordinator hold using the same recheck path as `--reset-at`. Before the deadline, the ticket is held, not stale or stalled. At the deadline the hold becomes clearable. It stays in place until `docket release ID`.

The command refuses malformed dates, non-UTC offsets, deadlines at or before the current time, and `--recheck` or `--reset-at` on a date hold. CLI help documents the new target. `ready --go` uses the existing “held by coordinator” wording and includes the date. No window files changed.

## JSON contract for docket-nwi.47 and go-state

- `hold --list --json` and the write response use existing fields: `waits_on: "until:<timestamp>"`, `recheck.reset_at` (canonical UTC), and `clearable` (boolean). The `waits_on` value preserves the input timestamp spelling.
- `stalled --json` adds optional `stale_holds[].waits_on` for date holds only. A clearable date hold has `waits_on: "until:<timestamp>"`, `reset_at`, and `clearable: true`, with no `condition` field. Other stale rows retain their existing shape.
- Modern `go-state.py` reads `docket stalled`. Its board helper passed the date row through in the CLI smoke test. The legacy reconstruction does not interpret date holds, and the modern helper still uses the reserved `limit:` reason convention to identify old model-limit holds. No skills code changed.

## Evidence

- Red: `cargo test -p docket-cli --no-default-features --locked --test pickup date_hold_is_listed_and_accounts_for_the_ticket_before_its_deadline` failed on the base with `expected a valid wait target`. The core deadline test initially failed on missing `stale_holds[].waits_on`. Removing the future check made the refusal test fail with exit 0 instead of 2; removing the record consistency check made the conflicting-deadlines test fail.
- Green: CLI `pickup` and `stalled` passed 42 tests. Core `go`, `pickup`, and `slot_holds` passed 40 tests. Focused Clippy with warnings denied and `cargo fmt --all --check` passed. `docket check` reported `valid: true` with existing ticket warnings.
- Real CLI smoke in a disposable repo: wrote a hold three seconds into the future. Before the deadline, `hold --list` showed `clearable: false` and `stalled` had no stale rows. After it, `stalled` reported board work and one `clearable: true` date row, the modern go-state board helper kept that row, `hold --list` showed `clearable: true`, and explicit release removed the hold.

## Review notes

### Standards

The new wait kind has explicit transitions and refusals in `crates/docket-core/src/pickup/kind.rs`. It shares the existing reset transitions. Fixed two precommit lint findings: extracted deadline handling from the store writer and replaced a redundant closure. No open findings.

### Spec

The controlled-clock test checks one nanosecond before the deadline and exactly at it. CLI tests cover input refusal and the offline `ready --go` projection. Existing condition and slot-hold tests passed. No open findings. No live window or browser check was required or run.

### Risk

Date holds reuse the persisted recheck shape. The store refuses a record with conflicting `waits_on` and `recheck.reset_at` deadlines; the reload test demonstrates that it is marked unreadable rather than cleared early. Existing condition tests and the live date-hold smoke cover the shared path. Older docket readers do not recognize `until:` and will mark the new record unreadable. Update installed readers before re-holding. The skills legacy fallback was not exercised.

## Coordinator follow-up

After merge and install, and only before the deadline, run from the docket checkout in Herdr:

```sh
docket hold docket-p9m.19.4 --reason 'Wait for the score-only collision measurement week to end' --waits-on until:2026-12-27T21:27:00Z
```

I did not change the real hold. No agent test sessions or scratch windows were started. Finished Herdr command terminals: `t6rb`, `t6rc`, `t6rf`, `t6rh`, `t6rm`, `t6rn`, `t6rq`, `t6rt`, `t6rw`, `t6rx`, `t6s2`.

## Final gate

Passing commit: `fcf2399351451d8261ea286b0ee9f6a73d072c6b`. Cached `origin/main` was already an ancestor at `f8e364126ac4675e58befc9342632ba623d49a88`.

```sh
cd ~/dev/utils/docket && timeout 7500 python3 ~/.agents/skills/dispatch/scripts/closeout.py gate docket-nwi.44 --gate-timeout 7200 --gate 'nice -n 19 env CARGO_BUILD_JOBS=3 RUST_TEST_THREADS=3 scripts/gate.sh'
```

Output (Herdr `t6s2`, exit 0):

```text
check_gate docket-nwi.44: ok
gates feat/docket-nwi.44-hold-until: ok
```

`builds/docket-nwi.44/gates.json` records that exact gate command and passing commit.
