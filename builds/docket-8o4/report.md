# Report: docket-8o4

## Root cause

`docket stalled` and `docket-window`'s stalled view classified live Herdr terminals purely by their reported Herdr turn state (`working` -> `Accounted::Building`), never inspecting whether a build terminal's process tree was blocked on a shared `flock` gate lock or running an overdue gate command. Even if `Accounted` had surfaced a problem on a live ticket, `Accounted::problem_with_live` filtered out any ticket present in `live` (`building_ids`), and `docket-cli/src/stalled/board.rs` only routed `TurnEnded | BuildBlocked | BuildError` into `needs_attention`.

## What changed

- **Linux `/proc` gate lock and process-tree inspection (`crates/docket-platform/src/gate_locks.rs`, `crates/docket-platform/src/lib.rs`):**
  - Added `docket_platform::gate_locks::inspect(root_pids: &[u32]) -> BTreeMap<u32, GateActivity>` behind the `client` feature.
  - On Linux, reads `/proc/stat` (`btime`), `/proc/self/auxv` (`AT_CLKTCK`, fallback `100`), `/proc/locks` (`FLOCK` held and `->` blocked entries), and `/proc/<pid>/{stat,cmdline,comm,cwd}` without `unsafe` or external tools.
  - Detects:
    1. `GateKind::BlockedOnLock`: a descendant `flock` CLI process (or `gate.lock` waiter) blocked (`-> FLOCK`) in `/proc/locks`, using `flock`'s start time as the wait start and resolving the lock holder's oldest leaf process (`pid`, sanitized `command`, and git worktree/cwd, preferring linked worktrees where `.git` is a file over the main checkout). Falls back to scanning `/proc/*/fd` when the recorded holder PID already exited leaving an orphaned child holding the open lock fd.
    2. `GateKind::RunningGate`: a descendant `flock` holding a `FLOCK` (measuring run time from `flock`'s direct child start time so prior lock-queue wait is excluded), a direct `gate.lock` holder, or a standalone gate command (`closeout.py gate` / `scripts/gate.sh`) without `flock`. Ignores unrelated agent `FLOCK`s (such as `agy`'s `presence/<id>.lock`) and prompt/editor mentions.
  - On non-Linux hosts (including macOS) or when `/proc` is unavailable or `root_pids` is empty, returns an empty map without error. Pure parsing/tree-analysis helpers compile and run unit tests on all targets.
- **Single-seam stall detection in `docket-core` (`crates/docket-core/src/herdr.rs`, `crates/docket-core/src/stalled.rs`, `crates/docket-core/src/stalled/ledger.rs`):**
  - Deserializes optional `pid` on Herdr `Terminal` and `Program` replies; `live_snapshot` runs `gate_locks::inspect` once per snapshot on background/CLI reads and attaches `Option<GateActivity>` to `herdr::Build`.
  - Added `GATE_STALL_LIMIT_SECS = 45 * 60` (45 minutes), `GateStallKind`, `GateHolder`, `GateActivity`, and `Accounted::GateStalled { terminal, stall, elapsed_minutes, holder }`.
  - `Accounted::problem` formats the terminal, elapsed duration (`46m`, `10h 45m`, etc.), reason (blocked on gate lock vs. gate command running), and holder (`pid`, `command`, `worktree`).
  - `Accounted::problem_with_live` keeps `Accounted::GateStalled` visible even while the ticket remains in `live` (so the build still occupies its capacity slot and is never re-dispatched, while surfacing in stalled views).
  - `waiting()` treats a `GateStalled` blocker as stalled for dependants; `Evidence::ledger_row` renders `GateStalled` builds (including design builds) as `Row::Stuck(why)` without prepending `"No mockup round is running."`.
- **CLI board and window integration (`crates/docket-cli/src/stalled/board.rs`, `crates/docket-cli/src/stalled.rs`, `crates/docket-window/src/lib.rs`):**
  - `docket-cli/src/stalled/board.rs` routes `Accounted::GateStalled` directly into `needs_attention` (never `skipped_builds`, even if `gh` pull request reads were skipped) and sets `board = "work"`.
  - `docket-window` tracks `gate_stalled` minutes per ticket in `Shell::set_builds` so crossing the 45-minute threshold (or recovering when the lock releases) triggers `cx.notify()` without spurious redraws before the threshold. Existing stalled chip and `Stuck` ledger layout are unchanged.

## Evidence

### Reproduction before the fix (`diagnosing-bugs`)

- Ran a scratch git repo with an approved `in_progress` ticket `test-1`, a scratch `gate.lock` held by `flock gate.lock sleep 30`, and a waiting `flock gate.lock python3 -c "print(1)"` exposed via mock `hc` as live terminal `t8` (`status: working`, `pid: <waiter>`).
- Verified kernel `/proc/locks` showed `67: FLOCK ADVISORY WRITE 1899348 ...` and `67: -> FLOCK ADVISORY WRITE 1899374 ...`.
- Pre-fix `target/debug/docket stalled --json` reported:
  - `tickets`: `[{"id":"test-1","title":"Read me","accounted":{"kind":"building","terminal":"t8"}}]`
  - `needs_attention`: `[]`, `board`: `"empty"`.

### TDD RED -> GREEN progression

1. `docket-platform::gate_locks`:
   - RED: `cargo test --locked -p docket-platform --features client gate_locks` failed on `live_flock_waiter_and_holder_report_holder_pid_command_and_worktree` (`waiter should report blocked on lock`).
   - GREEN: 11/11 tests pass, covering real Linux `flock` waiter/holder, `bash scripts/gate.sh` without a lock file, orphaned fd holder fallback, `/proc/locks`, `/proc/<pid>/stat` with spaces/parentheses in `comm`, `/proc/self/auxv` `AT_CLKTCK`, `cmdline` NUL decoding, ignoring agent presence locks, and linked-worktree resolution.
2. `docket-core::stalled`:
   - RED: `cargo test --locked -p docket-core --test stalled` failed on `gate_blocked_and_running_builds_stall_only_after_limit` (returned `Building` past the 45-minute limit).
   - GREEN: 6/6 integration tests + 2/2 unit tests pass (`at_limit` stays `Building`, `past_limit` returns `GateStalled` with holder details, surfaces through `problem_with_live` while `live`, marks dependants as waiting on a stalled blocker, and renders `Row::Stuck` for normal and design tickets).
3. `docket-cli::stalled` & `docket-window`:
   - RED: `cargo test --locked -p docket-cli --no-default-features --bin docket stalled::tests` failed with `left: "empty", right: "work"` before `board.rs` handled `GateStalled`.
   - GREEN: `docket-cli` unit tests (including real Linux `flock` -> `gate_locks::inspect` -> `board::observe_at_secs` -> JSON `needs_attention` + human output) and all 19 `docket-cli` `tests/stalled.rs` integration tests (including fresh `flock` waiter staying `building` and lock-file-free operation) pass.
   - `cargo test --locked -p docket-window --lib ledger::stalled`: 2/2 GPUI tests pass (`gate_stalled_live_build_appears_in_window_stalled_chip_and_stuck_ledger` and `stalled_matches_work_approvals_across_pickup_states`).

### Final gate (recorded)

- Command executed from `~/dev/utils/docket` under `flock /tmp/claude-1000/s/154433767668/scratchpad/gate.lock`:
  - `python3 ~/.agents/skills/dispatch/scripts/closeout.py gate docket-8o4 --gate 'nice -n 19 env CARGO_BUILD_JOBS=3 RUST_TEST_THREADS=3 scripts/gate.sh'`
- Result: exit `0` (`check_gate docket-8o4: ok`, `gates fix/docket-8o4-gate-stall: ok`) in 4m19s.
- Recorded gate receipt (`~/dev/utils/docket/builds/docket-8o4/gates.json`):
  - `base`: `1d894a5db319efccf85f616f835f9c4c7dc1d0b2`
  - `tip`: `d98fe24827bda9ec842a97c6fff1beb961e75c03`
  - `gates`: `["nice -n 19 env CARGO_BUILD_JOBS=3 RUST_TEST_THREADS=3 scripts/gate.sh"]` (`exit: 0`)
- Text & platform boundary guards: `lint floor ok (68 entries, 6 crates)`, `crates/docket-platform/tests/boundary.rs: OK`, `text guard ok (1269 tests, 0 expectations)`.

## What docket should expose for the skills-repo unpark-wake half

Today `docket stalled --json` already exposes:
- `board`: `"work"` when any `needs_attention` (including `gate_stalled`), `finished_epics`, `needs_design`, or unclaimed ready work exists, else `"empty"`.
- `needs_attention`: array of actionable build stops, now including `kind: "gate_stalled"` with `id`, `terminal`, `stall` (`"blocked_on_lock"` | `"running_gate"`), `elapsed_minutes`, and `holder: { pid, command, worktree }`.
- `tickets`: per-ticket `accounted` rows (where `accounted.kind` is `"stalled"`, `"gate_stalled"`, `"turn_ended"`, `"build_blocked"`, `"build_error"`, etc.).

For the skills-repo unpark hook to wake the coordinator without re-implementing stall counting:
- `go-state.py` can already wake on `report["board"] == "work"` or non-empty `report["needs_attention"]` (and read `holder.pid`, `holder.command`, `holder.worktree` directly from `needs_attention` entries where `kind == "gate_stalled"`).
- If a lightweight wake trigger wants a single integer without iterating `tickets`, a follow-up ticket can add a top-level `stalled_count: usize` (matching the count printed by human `docket stalled`) and/or `gate_stalled_count: usize` to `docket stalled --json` (deferred here to keep `unscoped-stalled.json` and existing JSON schema unchanged unless requested). Note also that `docket unpark --owner` runs before the hook inspects `docket stalled --json`; while parked, `docket stalled` returns `board: "empty"` and empty `tickets`, so the wake hook must run *after* unparking clears the parked flag.

## Review notes

### Standards
- **Fixed during build:**
  - Replaced `Result::ok`, `Result::unwrap_or_default`, `String::from_utf8_lossy`, `let _ =`, and integer division `/` with repo-compliant idioms (`let Ok(...) else`, `.into_iter().next()`, `utf8_chunks()`, `drop(...)`, `checked_div`).
  - Disambiguated `\x005` in `parse_cmdline` test to satisfy `clippy::octal_escapes`.
  - Kept all functions (including tests and `ledger_row`/`observe_with`) under `clippy::too_many_lines` (100 lines).
  - Kept all `/proc`, `std::os`, and `cfg(target_os = "linux")` production code strictly inside `docket-platform`, verified by `crates/docket-platform/tests/boundary.rs`.
- **Open:** None.

### Spec
- **Verified against brief & ticket:**
  - Blocked on gate lock > 45m -> reported in `docket stalled`, `docket stalled --json` (`needs_attention` + `tickets`), and `docket-window` stalled chip & `Stuck` ledger, naming holder `pid`, `command`, and `worktree`.
  - Gate command running > 45m (both under `flock` and standalone `scripts/gate.sh` / `closeout.py gate`) -> reported similarly.
  - Read-only (never kills or releases locks).
  - Named constant (`GATE_STALL_LIMIT_SECS = 45 * 60`), no new settings.
  - Works without Herdr and without any lock file.
  - No UI layout/visual changes beyond stalled items appearing in existing stalled surfaces.
  - Skills-repo unpark-wake glue was not built; interface recommendation documented above.
- **Open:** None.

### Risk
- **Fixed during review:**
  - Probed real `agy` processes on this host and caught that `agy` holds a `FLOCK` on `~/.gemini/antigravity-cli/presence/<id>.lock` for its whole lifetime; scoped holder/waiter matching to `flock` CLI invocations and `gate.lock` fds so long-running `agy` builds are never falsely flagged.
  - Measured `RunningGate` start time from `flock`'s direct child rather than `flock` itself so a build that queued 40m and ran 10m does not falsely report 50m of gate execution.
  - Added unit tests for `parse_auxv_clktck` and `parse_cmdline` so macOS `--all-targets` builds have zero `dead_code` warnings under `CARGO_BUILD_WARNINGS=deny`.
- **Unverified / residual risk:**
  - Not compiled or executed on macOS hardware (Linux host only); macOS compilation path (`#[cfg(not(target_os = "linux"))]`) was audited for unused-code cleanliness and uses `#[cfg(any(target_os = "linux", test))]` on pure helpers.
  - On Linux, if a lock holder runs under a different UID so `/proc/<pid>/fd` and `/proc/<pid>/cwd` are unreadable, `holder.worktree` falls back to `None` and `holder.pid` still reports the kernel-recorded holder PID from `/proc/locks`.

## Remaining work

- Skills-repo half of `docket-8o4` (waking the coordinator on unpark and handling `gate_stalled` in dispatch instructions) — explicitly out of scope for this docket build.

## Commits & branches

- Worktree: `~/dev/utils/docket-gatestall`
- Branch: `fix/docket-8o4-gate-stall` (merged integration tip `1d894a5db319efccf85f616f835f9c4c7dc1d0b2`; not pushed)
- Commits:
  - `41991af5` `fix(docket-8o4): surface gate-blocked and overdue gate builds as stalled`
  - `322dd633` `chore(docket-8o4): merge integration tip 1d894a5d`
  - `3715cb03` `fix(docket-8o4): disambiguate null escape in parse_cmdline test`
  - `d98fe248` `chore(docket-8o4): keep stalled test helpers under clippy line limit`
- Passing HEAD: `d98fe24827bda9ec842a97c6fff1beb961e75c03`
- Scratch terminals started: none (ran in `agy`).
