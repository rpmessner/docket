# Report: docket-ewl

## What changed

Added one shared rule in `docket-core` (`crates/docket-core/src/doc/loop_record.rs` and `crates/docket-core/src/herdr.rs`) that accounts an `in_progress` ticket as building in its coordinator terminal when:
1. its loop document (`builds/<ticket>/loop.md` in the main checkout, resolved the same way as `docket doc path loop TICKET`) parses cleanly as a regular non-symlink file with `- Author: coordinator` and a valid `- Coordinator: ADDRESS`,
2. that coordinator terminal is `State::Live` in the Herdr snapshot (regardless of `status.state`, e.g. `idle` or `working`), and
3. no explicit `ticket=` build terminal already claims the ticket.

When the coordinator terminal is gone (finished or absent), the ticket is not counted as building and surfaces as `stale_claim: true` / `claimed, nothing running` / stalled exactly as before. When Herdr is unavailable, behaviour is unchanged. Ordinary builds without `Author: coordinator` continue using their `ticket=` terminals, and build-capacity slot counts (`snapshot.builds`) are unchanged.

### Files changed

- **Core (`63cab9a9`)**:
  - `crates/docket-core/src/doc/loop_record.rs`, `crates/docket-core/src/doc.rs`: extracted `read_loop_at` shared by `read_loop` and `pub(crate) fn read_loop_in`; added `LoopRecord::self_build_coordinator`.
  - `crates/docket-core/src/herdr.rs`: added `self_builds` storage and shared rule helpers (`loop_root`, `self_build_coordinator`, `visit_self_builds`) backing `Snapshot::observe_repo`, `Snapshot::observe_claimed`, `Snapshot::terminals_for`, `Snapshot::building_ids`, `Snapshot::building_ids_for`, and `live_tickets_for`.
  - `crates/docket-core/src/check.rs`: switched claim check and ready-go count to `s.building_ids_for(repo)`.
  - `crates/docket-core/src/remote/notify.rs`: switched `recheck` to `herdr::snapshot()?` + `snapshot.building_ids_for(&repo)`.
  - `crates/docket-core/src/repository/write/triage.rs`, `crates/docket-core/src/repository/write/remote.rs`: switched `live_tickets()` to `live_tickets_for(...)`.
- **CLI (`b287c684`)**:
  - `crates/docket-cli/src/output.rs`: `live_labels(repo)`, `Facts::read` (`terminals_for(repo)`), and `tickets` (`observe_repo(repo)` + `Snapshot::building_ids`).
  - `crates/docket-cli/src/stalled.rs`: `snapshot.observe_repo(repo)` so `stalled` accounts live self-builds as `Accounted::Building { terminal: coordinator }`.
  - `crates/docket-cli/src/graph.rs`, `crates/docket-cli/src/ages.rs`: passed `repo` to `output::live_labels(repo)`.
  - `crates/docket-cli/src/remote.rs`: computed per-project `ids` and `terminals` from `live.snapshot` via `Builds::ids` / `Builds::terminals`.
  - `crates/docket-cli/tests/graph.rs`: added end-to-end integration test `coordinator_self_build_is_building_until_coordinator_is_gone`.
- **Window (`6029c448`)**:
  - `crates/docket-window/src/model.rs`: added `Claimed` (`Arc<[(PathBuf, Vec<String>)]>`) populated in `Model::refresh_routes` and applied to `window_snapshot()`.
  - `crates/docket-window/src/lib.rs`, `crates/docket-window/src/wake.rs`: observed `claimed` during `Shell::poll` and `Shell::retry`; updated `Shell::set_builds` to invalidate and update whenever `self.live != live || self.builds != labels` (not only when `self.builds` changes).
  - `crates/docket-window/src/wake/store.rs`: switched `confirmed` to `snapshot.building_ids_for(&repo)`.
  - `crates/docket-window/src/input_tests/wake.rs`: added window test `coordinator_self_build_clears_stale_claim_and_stalled`.

## Evidence

### TDD RED → GREEN
1. **Core seam (`crates/docket-core/src/herdr.rs`)**:
   - RED: `cargo test -p docket-core --lib herdr::tests::coordinator_self_build --locked` failed on assertion (`left: None, right: Some(Build { terminal: "t2j6", turn: Building })`).
   - GREEN: `cargo test -p docket-core --lib --locked` passed `108 passed; 0 failed` (covering live idle coordinator, absent coordinator, finished coordinator, `observe_repo`, non-`in_progress` ticket exclusion, ordinary worker loop exclusion, explicit `ticket=` precedence, and linked git worktree main-checkout resolution).
2. **CLI seam (`crates/docket-cli/tests/graph.rs`)**:
   - RED: `cargo test -p docket-cli --no-default-features --test graph coordinator_self_build --locked` failed on assertion (`left: true, right: false` for `stale_claim`).
   - GREEN: `cargo test -p docket-cli --no-default-features --test graph --locked` (`6 passed; 0 failed`) and `--test stalled --locked` (`18 passed; 0 failed`), covering `ready --unmarked --json`, `ready --json`, `ready --go --json`, `check --json`, `graph`, `stalled --json` with coordinator live, gone, and Herdr unavailable.
3. **Window seam (`crates/docket-window/src/input_tests/wake.rs`)**:
   - RED: `cargo test -p docket-window --lib coordinator_self_build_clears_stale_claim_and_stalled --locked` failed on `assert!(!docket_core::graph::stale_claim(ticket, shell.live.as_ref()))`.
   - GREEN: `cargo test -p docket-window --lib coordinator_self_build_clears_stale_claim_and_stalled --locked` passed (`1 passed; 0 failed`), verifying `stale_claim`, `shell.terminals`, and `state.stalled` with coordinator live and after coordinator finishes.

### Read-only live probe against `~/dev/utils/docket`
Ran the freshly built `target/debug/docket` against the real main checkout:
- `docket check --json`: `docket-f92: claimed, nothing running` disappeared (real active coordinator self-build with `Author: coordinator`, `Coordinator: t2j6`, no build terminal); `docket-xg4.1: claimed, nothing running` remained (ordinary build without `Author: coordinator`).
- `docket ready --json`: `docket-xg4.1` remained `stale_claim: true`; `docket-f92` was not listed as `stale_claim`.
- `docket stalled --json`: `docket-f92` accounted as `{"kind": "building", "terminal": "t2j6"}`; `docket-ewl` kept its explicit `ticket=` terminal `{"kind": "building", "terminal": "t2nc"}`.

## Review findings (against `866e108aaea2865ea736562e48ab9b2b19b5f1df`)

- **Standards**: Ready. No Critical or Important findings. Zero `#[allow]` / `#[expect]` attributes added; core dependency boundaries preserved; `read_loop` and `read_loop_in` share `read_loop_at`. Minor note (open, intentionally deferred): `observe_claimed` may read `loop.md` for an ordinary `in_progress` build that already has a `ticket=` terminal, which fails closed cheaply on background threads and is ignored by `ticket_terminals`.
- **Spec**: Ready. No Critical or Important findings. All requirements from `docket-ewl` and `brief.md` are met using one shared rule across `ready`, `check`, `stalled`, `capacity`, `graph`, `ages`, `remote`, `triage`, and `docket-window`. Declined to judge: multi-ticket self-build loop docs whose secondary tickets lack their own `builds/<id>/loop.md` (spec explicitly scopes to `docket doc path loop TICKET`).
- **Risk**: Ready. No Critical or Important findings. Safety fact (proof level 5): `self_builds` only ever affects `in_progress` tickets whose regular non-symlink `builds/<id>/loop.md` parses with `author == Some("coordinator")`, whose `coordinator` terminal is `State::Live`, and which have no explicit `ticket=` terminal; `snapshot.builds` (capacity slot count) and offline Herdr behaviour are untouched. Cleared: `Shell::set_builds` invalidation when `self.live` changes without `self.builds` changing; `Model::claimed` refresh on ticket edits and 3-second polling; symlink/malformed `loop.md` fail-closed handling.

## Remaining work

None. No child sessions or scratch windows were started.

## Commits

- `63cab9a9` `feat(docket-ewl): account coordinator self-builds in herdr snapshot`
- `b287c684` `feat(docket-ewl): use shared self-build rule across CLI views`
- `6029c448` `feat(docket-ewl): observe coordinator self-builds in window`

## Final gate

- **Passing HEAD**: `6029c4482d67d0f4f71b107e93535161b9b6df17`
- **Command**:
  ```sh
  flock /tmp/claude-1000/s/154433767668/scratchpad/gate.lock python3 ~/.agents/skills/dispatch/scripts/closeout.py gate docket-ewl --gate 'nice -n 19 env CARGO_BUILD_JOBS=3 RUST_TEST_THREADS=3 scripts/gate.sh'
  ```
- **Output** (exit code 0):
  ```text
  check_gate docket-ewl: ok
  gates feat/docket-ewl-self-builds: ok
  ```
