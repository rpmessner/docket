# docket-nwi.16 report: grant notices to the coordinator

Branch `feat/docket-nwi.16-grant-notices` (worktree `~/dev/utils/grantnotice`). Status: complete, gate green at `ff71b63c`. Nothing pushed; no PR opened.

## What changed

- **Notice text and timing** (`crates/docket-core/src/slots/notice.rs`, new): `owed()` picks the grant lines a read wrote; `start_by()` is the grant's expiry (`at + 10 min`) in local time as `HH:MM`; `text()` produces `Slot granted: <ticket>, <job>. Start it by <HH:MM>.`
- **Route variant** (`crates/docket-core/src/question/delivery.rs`): `Wake::Granted { ticket, job, start_by }`. `grant_line()` validates the ticket id and the `HH:MM` before any Herdr contact, then prefixes `[docket] `. The shared suffix/paste tail moved into `deliver()` with no behaviour change (needed for the line-count lint).
- **Sender** (`crates/docket-cli/src/slots.rs`): `Machine::read` calls `notify()` after the history append and after the machine lock is dropped. Only grant lines the read just wrote are sent, each to the granted project's coordinator route (`config.resolve`). Parked and unreachable routes send nothing and return no error, because `attempt` fails and the failure is dropped, as the unpark notice does.
- **Window** (`wake.rs`, `wake/deferred.rs`): `Wake::Granted` is explicitly unused on the window's wake path (grants are sent by the slot read), so those matches return nothing.
- **Tests**:
  - `slots::notice` unit tests: wording, expiry time in UTC and America/New_York, start-by validation.
  - `slot_history.rs::each_grant_is_owed_one_notice_and_a_regrant_after_a_lapse_another`: a second read of the same grant owes nothing; a lapse pauses the project (nwi.12); the coordinator's read re-grants at a new time, owed one new notice (`10:22`).
  - `docket-cli/tests/slots.rs`: `a_grant_is_noticed_to_the_coordinator_once_across_reads` (fake `hc` records exactly one `send --json --if working t42 [docket] Slot granted: apple-…, build. Start it by HH:MM.` across two `capacity` reads) and `an_unreachable_coordinator_gets_no_notice_and_the_grant_stands`.

## Decisions I took (flag if wrong)

1. **Dedup is the history write itself.** A grant is written once under the machine lock; a second reader finds it in history and writes nothing new, so it owes nothing. A re-grant after a lapse is a new line with a new time. This is the grant-as-key rule from the brief. No new persisted "notified" state.
2. **Only `docket capacity` ranks.** The window does not rank slots itself, so the "window read" and "CLI read" are both `capacity` reads. Both go through the same write-once path.
3. **Job names:** New → `build`, DesignRound → `design round`, FixRound → `fix round`, Resume → `resume`, StepUp → `step-up`, AfterPick → `build after pick`, SelfBuild → `self build`. The spec leaves wording to the builder; `fix round` matches the brief's example.
4. **`[docket] ` prefix** on the line, like the other route notices.

## Evidence

- `cargo fmt --all --check`: clean.
- `cargo clippy -p docket-core -p docket-cli -p docket-window --all-targets --all-features --locked`: clean (after the `send_line` extraction).
- Focused: `slot_history` 15/15; `docket-cli --test slots` 17/17 (includes the two new CLI tests).
- Final `scripts/gate.sh` run directly in the worktree at `ff71b63c`: exit 0 (fmt, clippy, test 516s, deny, lint-floor, guard-text, script-tests 3s, mac-tests).

## Merges

- Integration tip `aae8c51c` (#409–#411): merged. Conflicts were "keep both" arms for `Wake::ResultsAccepted`; the `deferred.rs` arm lists both variants.
- Integration tip `63717604` (#413, grant lapse): merged. Conflicts were "keep both" module and test additions. The regrant test now goes through the coordinator's read, since a lapse pauses the project (decision 23).

## Commits (this branch)

- `c11e07ef` feat(slots): grant notice text and route wake
- `f955a7f4` feat(slots): send one grant notice to the project's coordinator
- `2880555a` fix(wake): keep send_line under the line limit
- `fc2935e6` merge aae8c51c
- `0b1cfc6a` merge 63717604
- `ff71b63c` test(slots): regrant after a lapse follows the coordinator's read

## Review notes

**Standards.** Clippy workspace lints pass. The `too_many_lines` failure after the merge was fixed by extraction, not by an allow. No `.ok()`, no `std::fs::write`, no string slicing in the new code.

**Spec (ticket acceptance).**
- One grant → one notice, even when two readers see it: covered by the write-once rule and the existing concurrent-reader test. Verified by the core and CLI tests.
- Lapsed then re-granted → second notice with the new time: covered by the core test (`10:22`).
- Parked or unreachable routes: no notice, no error, grant stands. Covered by the unreachable CLI test. Parked projects get no grants (spec 28), so no notice.

**Risk.**
- *Side effect in a read.* `docket capacity` now can send a Herdr `send` when it writes a grant. It is the only ranking reader (checked: `Machine::read` has one caller). Spec decision 22 requires the notice at grant time, so this is intended.
- *Crash window.* If the process dies between the history append and the send, that grant's notice is never sent. There is no retry. Ambiguous (`Uncertain`) sends are not retried, as with ready notices.
- *Unreachable at grant time.* A grant made while the coordinator is unreachable sends nothing, and nothing resends it when the route returns. Ready notices do resend once reachable. This does not match "behave as ready notices do today" for that case. Possible follow-up: a pending-notice record. Not built here; it changes persisted state. **Needs your decision.**
- *Wire formats.* No wire or persisted format changed. `Wake` is local only.
- *Concurrency.* The send happens after the lock is dropped; ordering relies on the write-once history.

**Correctness of the lapse change.** The lapse behaviour (nwi.12) is now in my branch via the merge. My regrant test follows the coordinator read.

## Remaining work

- Nothing in scope. Open items: the unreachable-at-grant retry question above (decision needed); the crash-window note.
- Discovered work: none filed. Per the brief, not creating tickets here.

## Try it

No user-facing change beyond the new coordinator notice line. Design: none. No preview unit, no walkthrough; browser checks: none.

## Gate

- Closeout capture from `~/dev/utils/docket` (main checkout): `closeout.py gate docket-nwi.16 --gate 'nice -n 19 env CARGO_BUILD_JOBS=3 RUST_TEST_THREADS=3 scripts/gate.sh'` → `check_gate docket-nwi.16: ok`, `gates feat/docket-nwi.16-grant-notices: ok`, at `ff71b63c`.
- Direct gate run in the worktree (closeout refuses linked worktrees with "run at the root of the main checkout"): `scripts/gate.sh` exit 0 at `ff71b63c`.
