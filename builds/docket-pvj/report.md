# docket-pvj report: map pickup for wayfinder Go work

Status: complete. Final gate passed at HEAD `96ee46db`.

## What changed

Go tickets labelled `wayfinder:research`, `wayfinder:prototype`, `wayfinder:grilling` or `wayfinder:task` now show pickup `map` instead of `unclaimed`. Map tickets are not unclaimed, not in `capacity.next`, not slot waits, and send no `[docket] ready` wake. Other pickups, unlabelled tickets and the `wayfinder:map` epic are unchanged.

- `crates/docket-core/src/pickup.rs`: new `Pickup::Map` (key and label `map`). `Pickup::at` returns `Map` only where the result would be `Unclaimed`, after the `WaitingForUndo` check. New `map_work(ticket)` checks the four labels.
- `crates/docket-core/src/stalled.rs` and `crates/docket-core/src/remote/notify.rs`: the slot-wait and deliverable-queue "unclaimed" predicates skip map work, so map tickets never take a slot or a ready notification.
- `crates/docket-cli/src/capacity.rs`: `Map` is neither counted nor listed in `next`.
- `crates/docket-cli/src/stalled/board.rs`: `Map` does not set the Work availability.
- Window: no code change. Its slot-wait closure and ready-wake check both compare against `Pickup::Unclaimed`, so `Map` is excluded automatically. The Go queue shows `Pickup::label()` (`map`) through the existing `Some(other)` arm.
- `docs/specs/docket.md`: pickup rules for `map`.

## Commits

- `2bc06ee2` feat(docket-pvj): map pickup for wayfinder Go work
- `bfe80c72` test(docket-pvj): wayfinder Go sends no ready wake
- `96ee46db` fix(docket-pvj): satisfy clippy in wayfinder tests

Branch `feat/docket-pvj-map-pickup`. Not pushed. No PR.

## Evidence

- CLI test `wayfinder_work_is_map_pickup_not_a_build_slot` (`crates/docket-cli/tests/pickup.rs`), with a scratch `hc` that reports no terminals and `build-limit` set:
  - labelled Go ticket: `ready --go` pickup `map`; absent from `ready --go --unclaimed`; absent from `capacity` `next`.
  - unlabelled Go ticket: pickup `unclaimed`; in `next` and in `--unclaimed`.
  - `build-limit 0`: unlabelled becomes `waiting_for_slot`, labelled stays `map`; `stalled` does not account the map ticket as `waiting_for_slot`.
- Window test `wayfinder_go_sends_no_ready_wake` (`crates/docket-window/src/input_tests/wake.rs`): a labelled and an unlabelled Go ticket are filed together. The unlabelled one appears in a `[docket] ready:` line; the labelled one appears in no ready line. The "needs your decision in Go" notice is a separate, pre-existing new-ticket message and names both tickets; the assertion only covers ready lines.
- Mutation checks (red, then restored):
  - Disabling the `map_work` branch in `Pickup::at` fails the window test (ready line `test-5gm test-zhy` contains the map ticket) and the CLI test.
  - Removing the `stalled.rs` exclusion fails the CLI test at the `stalled` assertion.
- Other suites pass: `docket-core` lib, `pickup`, `stalled`, `steps`, `graph` CLI tests.
- `cargo clippy -p docket-core -p docket-cli -p docket-window --all-targets --all-features --locked` with `CARGO_BUILD_WARNINGS=deny`: clean.
- Note on TDD: I wrote the implementation before the tests. The tests were then checked red by mutation, as above. They were not written test-first.

## Final gate

Command, run from `~/dev/utils/docket` under the shared lock:

    flock /tmp/claude-1000/s/154433767668/scratchpad/gate.lock timeout 3600 python3 ~/.agents/skills/dispatch/scripts/closeout.py gate docket-pvj --gate 'nice -n 19 env CARGO_BUILD_JOBS=3 RUST_TEST_THREADS=3 scripts/gate.sh'

Result: `gates feat/docket-pvj-map-pickup: ok`, exit 0, tip `96ee46dbf46aef3e36e7de7b4d55081905a87e6d`. Recorded in `builds/docket-pvj/gates.json`.

`scripts/gate.sh` runs: `cargo fmt --check`, `cargo clippy --workspace --all-targets --all-features --locked` (warnings denied), `cargo test --workspace --locked`, `cargo deny --locked check`, `lint_floor.py`, `guard-text.sh`, and the Python unit tests.

The first gate run at `bfe80c72` failed on clippy in my new tests (`is_empty` lint, disallowed `fs::write`). Log: `builds/docket-pvj/gate-fail-1.log`. Fixed in `96ee46db` and re-run green.

I recorded the gate as one command (`scripts/gate.sh`), not as one `--gate` per sub-command. The sub-commands are listed above.

## Review notes

Standards:
- Fixed: clippy findings in the new tests (see gate log).
- Open: `docket` help text and `skill.txt` do not mention the `map` pickup value. I left them alone because help output may be snapshot-tested.

Spec:
- Met: `ready --go` pickup `map`; not in `--unclaimed`, `next`, slot waits or ready wakes; unlabelled Go tickets unchanged; `wayfinder:map` epic unchanged; no status changes.
- Not verified: how the Go queue row renders `map` on screen. I did not run the window or take a screenshot. The brief lists no browser checks.

Risk:
- Wire format: `pickup` gains the string value `map` in `ready --go --json`. No new fields. Consumers must accept it: `go-state.py` in the skills repo (sk-ko3). The skills side should treat `map` as not-buildable.
- Public API: `Pickup` gains a variant and `docket_core::pickup::map_work` is public. All matches in this workspace compile.
- Persistence, concurrency, shared config: none touched.
- Unverified: the remote notification path (`remote/notify.rs`) has the exclusion but no direct test. The window wake test covers the window path.

Open question for the coordinator (not built, since it is not a change in this scope):
- `docket stalled` still reports map tickets as `stalled: Nothing is working on this`, as it already did for unclaimed Go work. Should map tickets appear in the stall list at all? A decision for the owner, not a bug in this change.

## Remaining work

None for the brief. Open items above.

## Try it

No user-facing preview was started. The brief lists no browser checks, so no `devserve` preview, walkthrough or recording. To check the CLI yourself in a scratch repo: `docket init --prefix demo`, file a ticket with `--labels wayfinder:research`, `docket go <id> --owner`, then `docket ready --go` should show `"pickup":"map"`.

## Herdr and cleanup

I started no child sessions and no `hc` terminals. Nothing to kill. Scratch files are under `/tmp` only.
