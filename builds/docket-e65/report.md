# Build Report: docket-e65

Branch: `feat/docket-e65-pickup-wake` (merged integration tip `783567ea`)
Passing HEAD: `28bde6fc207bcbcbd751ebaebfeec78d0dc3c86a`

## Commits
- `dd242fa2` — `feat(docket-e65): add coordinator machine-condition holds with recheck`
- `d555d247` — `feat(docket-e65): wake coordinator and leave in_review on PR send-back`
- `51e66634` — `feat(docket-e65): detect usage-limit stops on build terminals in stalled`
- `e76e617f` — `Merge commit '783567ea' into feat/docket-e65-pickup-wake`
- `28bde6fc` — `refactor(docket-e65): address clippy lints and review findings`

## What changed

### 1. Coordinator machine-condition holds with recheck
- Added `docket_fsm::machine!` in `crates/docket-core/src/pickup/kind.rs` modeling every hold kind's ownership (`Owner` vs `Coordinator`), claim-fallback preservation, recheck requirement, and reset-time clearability in one exhaustive table (`TABLE`).
- Promoted `HoldKind`, `ConditionKind` (`auth`, `quota`, `harness`), `HoldOwner` (`owner`, `coordinator`), and `Recheck` (`command`, `reset_at`) in `crates/docket-core/src/pickup.rs`, replacing ad-hoc string checks in `holds.rs` and `pickup::dispatch`.
- Extended `docket hold` (`crates/docket-cli/src/catalog.rs`, `write.rs`, `holds.rs`) to accept `--waits-on condition:<auth|quota|harness>` with required `--recheck <command>` and/or `--reset-at <UTC RFC 3339 ending in Z>`. Rejects missing rechecks on condition holds and rejects `--recheck`/`--reset-at` on non-condition holds.
- Persisted only `recheck` on disk; derived `owner` and `clearable` are joined on read (validated `None` on disk load, matching `ask_text`). Docket never runs `recheck.command` on its own timer.
- Condition holds stay coordinator-owned (`pickup: "held"`, `hold.owner: "coordinator"`, window **In hand** / `Held`, never `waiting_on_you`, never `building` even on `in_progress` tickets without a live build, no owner step, not `stale_claim`, and no 1-hour `rescope` expiry).
- Once `reset_at <= now`, condition holds report `clearable: true` in `docket hold --list --json`, `docket ready --go --json`, and `docket stalled --json` (`stale_holds` entry with `clearable: true`, `condition`, `reset_at`, `Accounted::Held.clearable: true`, and `board: "work"`).

### 2. Send-back wake delivery and leaving `in review`
- Added `Wake::SentBack(Box<sent_back::Record>)` and `delivery::sent_back_result` in `crates/docket-core/src/question/delivery.rs` sharing one `sent_back_line` formatter.
- Updated `crates/docket-window/src/pulls.rs`, `pulls/send_back.rs`, `wake.rs`, and `wake/deferred.rs` so pre-paste refusals (`DeliveryError::Refused`) or an offline non-parked coordinator enqueue `Subject::SentBack` in deferred wakes for automatic retry/replay while preserving the ticket hint and updating the saved `sent_back::Record` once delivered.
- Retired matching `--waits-on <pull-url>` holds on non-watched send-back in both `crates/docket-window/src/pulls/send_back.rs` (plus immediate in-memory cache update) and `crates/docket-core/src/remote/pulls.rs`.
- Excluded open PRs whose current `head_ref_oid` has a saved send-back record from review status in `crates/docket-cli/src/stalled.rs` (`pull_index` / `reviews`, while keeping `branches` intact for `unreported`) and in `crates/docket-window/src/pulls.rs` (`ticket_reviews` and `branch_pull`). Pushing a new commit automatically restores `in_review`.

### 3. Usage-limit stop detection in `docket stalled`
- Added `crates/docket-core/src/stalled/usage_limit.rs` (`UsageLimit`, `detect(screen, app)`) to classify known usage-limit messages on a build terminal's final visible screen for `agy`, `pi`, and `codex`, stripping ANSI escapes, editor chrome, footers, Pi `/bug` hints, and agy quota menus, rejecting quoted/example fixtures, and extracting optional UTC `reset_at`. Unknown text returns `None`.
- Added `Snapshot::inspect_usage_limits` in `crates/docket-core/src/herdr.rs` (called from `docket stalled`) to inspect final screens (`hc read --lines 0 --json <addr>`) of live stopped build terminals (`Turn::Ended | Blocked | Error`) and the latest finished non-scratch build terminal (from `loop.md` and `hc ls --all --label ticket=<id>`) for in-progress/unblocked/looped approved tickets under a bounded 3s deadline.
- Added `Accounted::UsageLimit { terminal, harness, detail, reset_at }` in `crates/docket-core/src/stalled.rs` and wired it into `needs_attention` (`board: "work"`, even when PR reads are skipped) in `crates/docket-cli/src/stalled/board.rs`, human `docket stalled` output, dependant `waiting()` propagation, and window `Stuck` ledger projection. Active holds (such as `condition:quota`) still take precedence once set.

## What skills need from docket's JSON

- **`sk-z5v` (timer wake on cleared limits/holds)**:
  - `docket hold --list --json` and `docket ready --go --json` (`row.hold`) expose `waits_on: "condition:<auth|quota|harness>"`, `owner: "coordinator"`, `recheck: { command?: string, reset_at?: string }`, and `clearable: bool` (true once `reset_at <= now`).
  - `docket stalled --json` exposes clearable condition holds in `stale_holds` (`{ id, reason, age_minutes, clearable: true, condition, reset_at }`), on `tickets[].accounted` (`{ kind: "held", reason, clearable: true }`), and flips `board` to `"work"`.
  - For command-based rechecks (`recheck.command`), `sk-z5v` reads the command from `docket hold --list --json`, runs it itself on its schedule, and runs `docket release <id>` when it passes; for `reset_at`, `sk-z5v` can schedule a wake at `recheck.reset_at` or check `clearable: true`.
- **`sk-vat` (model fallback & first-turn limit marking)**:
  - `docket stalled --json` reports usage-limit stops in both `tickets[].accounted` and `needs_attention[]` with `{ id, kind: "usage_limit", terminal, harness?: "agy"|"pi"|"codex", detail, reset_at?: "<UTC RFC 3339>" }` and sets `board: "work"`.
  - `sk-vat` can read `needs_attention` entries with `kind == "usage_limit"` (and optional `harness` / `reset_at` / `detail`) to mark the model limited and launch a fallback, or set a `condition:quota` hold with `--reset-at`.
- **`sk-flt` (scoped harness questions)**:
  - A coordinator can hold only affected tickets with `docket hold <id> --reason <text> --waits-on condition:harness --recheck <cmd>` (or `--waits-on <question-id>` when waiting on an open owner question). Unaffected tickets stay `pickup: "unclaimed"` in `docket ready --go --json`.
  - `docket ready --go --json` keeps all existing `Pickup` string values unchanged (`"held"`, `"in_review"`, `"unclaimed"`, etc.), so `go-state.py`'s `PICKUPS` validation remains compatible.

## Evidence (TDD & Verification)

### RED → GREEN highlights
1. **Slice 1 (machine-condition holds)**:
   - RED: `cargo test -p docket-cli --no-default-features --locked --test pickup machine_condition_hold_belongs_to_coordinator_and_reports_clearable_after_reset` failed with `error: unknown option --recheck`.
   - GREEN: `docket-core` (`pickup::kind::tests::every_hold_kind_transition_is_declared_and_only_conditions_recheck`, `tests/go.rs::condition_holds_validate_recheck_do_not_persist_derived_fields_and_do_not_expire_like_rescope`, `tests/pickup.rs`) and `docket-cli` (`tests/pickup.rs::machine_condition_hold_validates_recheck_and_belongs_to_coordinator`, `machine_condition_hold_reports_clearable_after_reset_and_releases`) passed.
2. **Slice 2 (send-back wake & leaving `in_review`)**:
   - RED: `cargo test -p docket-cli --no-default-features --locked --test stalled sent_back_pull_wakes_coordinator_retires_pull_hold_and_leaves_in_review` failed on `assert!(!root.join(".git/docket/hold").join(ROOT).exists())` (pull hold stayed and PR remained `in_review`).
   - GREEN: Passed in `docket-cli` (`tests/stalled.rs`, `tests/remote.rs`), `docket-core` (`question::delivery::tests`), and `docket-window` (`input_tests::wake::send_back` 11/11 including new `leaves_in_review_and_retires_pull_hold`).
3. **Slice 3 (usage-limit detection in `docket stalled`)**:
   - RED: `cargo test -p docket-cli --no-default-features --locked --test stalled stalled_reports_usage_limit_stops_for_pi_agy_codex_and_keeps_unknown_unchanged` failed with `assertion left == right failed: left: "build_error", right: "usage_limit"`.
   - GREEN: Passed in `docket-core` (`stalled::usage_limit::tests` for pi/agy/codex and false-positive rejection) and `docket-cli` (`tests/stalled.rs::stalled_reports_usage_limit_stops_for_pi_agy_and_codex`, `stalled_keeps_unknown_terminal_screens_and_quota_holds_unchanged`).

## Review notes

### Standards
- Checked `AGENTS.md` and workspace lints (`Cargo.toml`): `docket_fsm::machine!` used once in `pickup/kind.rs` with exhaustive `TABLE` tests; zero `#[expect]`/`#[allow]`; no `serde_json::Value`, `fs::write`, or `.ok()` in production/test code; crate boundaries intact.
- Fixed during review: split functions over 100 lines (`holds.rs`, `output.rs`, `write.rs`, `pulls.rs`, CLI tests), replaced 5-tuple return with `PullNoticeOutcome`, eliminated `Result::ok()` / `manual_ok_err` in `usage_limit.rs` and `pickup.rs`.
- Open: none.

### Spec
- Checked every requirement in `brief.md` and `tickets/docket-e65.md`: typed machine-condition holds (`auth`, `quota`, `harness`) with command/reset_at rechecks, coordinator ownership in `ready --go` and window without new visuals, `clearable` reporting on reset pass, send-back wake delivery + retiring pull holds + leaving `in_review` until a new head is pushed, and usage-limit detection for agy/pi/codex with unknown screens unchanged.
- Fixed during review: preserved pull `ticket` hint when enqueueing deferred `Subject::SentBack` after `Contact::resolve` returns `None` so scoped initiative coordinators receive the replayed wake.
- Open: none.

### Risk
- Persistence: `Hold` new fields (`recheck`, derived `owner`/`clearable`) use `#[serde(default, skip_serializing_if = "Option::is_none")]`, and `Hold::valid` rejects derived fields on disk; existing hold files remain byte-compatible.
- Wire/CLI compatibility: `Pickup` string keys and `docket stalled --json` top-level board schema remain compatible with `go-state.py`.
- Performance/timeouts: Fixed during review — bounded finished-terminal usage-limit lookups in `Snapshot::inspect_usage_limits` to `in_progress`, unblocked, or `loop.md`-tracked approved tickets and stopped early at the 3s deadline so large blocked backlogs never trigger excessive `hc` calls.
- Open: none.

## Remaining work
- None for docket's half (`docket-e65`). The companion skills work (`sk-z5v`, `sk-vat`, `sk-flt`) is tracked separately in the skills repo.
- No child terminals or scratch windows were started or left open.

## Final gate

Command run from `~/dev/utils/docket`:
```sh
(cd "~/dev/utils/docket" && flock /tmp/claude-1000/s/154433767668/scratchpad/gate.lock timeout 3600 python3 ~/.agents/skills/dispatch/scripts/closeout.py gate docket-e65 --gate 'nice -n 19 env CARGO_BUILD_JOBS=3 RUST_TEST_THREADS=3 scripts/gate.sh')
```

Recorded gate command:
- `nice -n 19 env CARGO_BUILD_JOBS=3 RUST_TEST_THREADS=3 scripts/gate.sh`

Passing HEAD: `28bde6fc207bcbcbd751ebaebfeec78d0dc3c86a`

Output:
```text
check_gate docket-e65: ok
gates feat/docket-e65-pickup-wake: ok
```
