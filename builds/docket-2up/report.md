# docket-2up report: foreign blocker read waits briefly for a shared lock

## Summary

`repository/blockers.rs` `read` now waits up to 50 ms for the shared lock on a foreign repo's common dir, using the same retry loop as `capacity::lock_within`. A fork-window failure with no writer present goes away. A writer that holds the lock past 50 ms still makes the read refuse, with the same error kind and message as before. The brief's Goal holds; no alternative needed.

Commit: `3fd5df73` on `fix/docket-2up-shared-lock-wait` (base `1798934f`). Not pushed. No PR.

## What changed

- `crates/docket-core/src/capacity.rs`
  - One retry loop, `retry_within(bound, attempt)`, shared by both modes.
  - `lock_within` (exclusive) keeps its old behaviour and error shape.
  - New `lock_shared_within` (shared). A refusal is `io::Error::from(WouldBlock)`, the same as the old `try_lock_shared` error.
  - New `READ_LOCK_WAIT = 50 ms`.
  - Two tests added to `lock_within_tests`.
- `crates/docket-core/src/repository/blockers.rs`: `read` calls `lock_shared_within(&lock, READ_LOCK_WAIT)`. The comment that said "never waits" is rewritten to describe the bound.
- `crates/docket-core/tests/foreign_lock.rs` (new): two read-level tests on a real foreign git checkout.
  - A writer holding the common dir exclusively makes the foreign edge refuse (`unreadable repo ... ` error, no status).
  - An unlocked common dir resolves the edge.

Lock file locations and formats are unchanged. No sleeps in tests. No public API change (`READ_LOCK_WAIT` and `lock_shared_within` are `pub(crate)`).

## Evidence

### Premise check

The brief's premise holds. Store writes take a blocking exclusive `lock()` on the common dir (`repository/store.rs:125` `with_common_store_lock`, `store/message.rs:290`). So a shared read in this process can legitimately be refused while a writer holds the lock. The question was whether a fork copy also refuses it when no writer holds.

### Probe (before and after)

Probe source: `builds/docket-2up/evidence/shared-read-probe.rs`. It is outside the worktree. Each run does 1,000,000 `open` + shared-lock + drop reads on one file. A writer thread takes `lock()`, holds about 50 µs, drops, and sleeps about 200 µs. A spawner thread runs `Command::new("true")` in a loop, which forks the process. "Spurious" counts failures where the writer's state flag was clear before and after the failure.

Before (`try_lock_shared`), `builds/docket-2up/evidence/probe-before-try-lock-shared.txt`:

| Arm | Runs | Failures per 1M | Spurious (no writer holding) |
| --- | --- | --- | --- |
| writer, no spawn | 3 | 14.2–15.0% | 660 / 1234 / 837 |
| writer + spawn | 3 | 17.2–17.8% | 31,945 / 28,888 / 30,366 |

Spawn without a writer: 0 failures in all runs (0 of 200k in each of the earlier arms). Spurious failures appear only when a writer has held the lock and a fork copy persists.

After (bounded, 50 ms, 5 ms retry), `builds/docket-2up/evidence/probe-after-bounded-50ms.txt`:

| Arm | Runs | Failures | Spurious | Max read wait |
| --- | --- | --- | --- | --- |
| writer, no spawn | 3 | 0 | 0 | 20–25 ms |
| writer + spawn | 3 | 0 | 0 | 15–20 ms |

Reads that hit a real (50 µs) holder waited up to about 25 ms and then succeeded. The bound leaves about 2× margin on this 16-core machine under spawn load.

### Tests

- `capacity::lock_within_tests::shared_wait_refuses_an_exclusive_lock_held_past_the_bound`: exclusive holder, `Duration::ZERO` bound → `WouldBlock`. Red first: the test did not compile until the helper existed.
- `capacity::lock_within_tests::shared_wait_takes_a_lock_released_during_the_wait`: exclusive holder released while the reader waits → taken.
- `foreign_lock::foreign_read_refuses_a_writer_holding_the_common_dir`: read-level refusal.
- `foreign_lock::foreign_read_takes_a_common_dir_released_before_the_read`: sanity, resolved edge.
- `foreign` (existing) still passes.
- `cargo fmt --all --check` clean; `cargo clippy -p docket-core --all-targets --all-features --locked` with `CARGO_BUILD_WARNINGS=deny` clean.

Note on the brief's wording "a shared lock released during the wait is taken": a shared holder never blocks another shared read, so the lock that matters is the exclusive writer. The test releases the exclusive holder.

### Final gate

Run from the main checkout, under the shared gate lock:

```
flock /tmp/claude-1000/s/154433767668/scratchpad/gate.lock timeout 3600 python3 ~/.agents/skills/dispatch/scripts/closeout.py gate docket-2up --gate 'nice -n 19 env CARGO_BUILD_JOBS=3 RUST_TEST_THREADS=3 scripts/gate.sh'
```

Output (`builds/docket-2up/evidence/final-gate-closeout.log`): `check_gate docket-2up: ok`, `gates fix/docket-2up-shared-lock-wait: ok`, exit 0.

Recorded in `builds/docket-2up/gates.json`: base `1798934f…`, tip `3fd5df737068c1ab3e7acff4efea68512b6d6548`, command `nice -n 19 env CARGO_BUILD_JOBS=3 RUST_TEST_THREADS=3 scripts/gate.sh`, exit 0. Closeout does not print `gate.sh`'s own output, so the per-test counts are not in the log. The gate's coverage is what `scripts/gate.sh` runs (fmt, clippy, workspace tests, deny, lint floor, text guard, python tests).

## Review findings

Code review of `1798934f..3fd5df73`, in this session, no subagents.

- **Standards:** no open findings. One retry loop, shared by both modes. No `#[allow]`, no sleeps in tests, workspace lints untouched. fmt and clippy clean.
- **Spec:** the bound is 50 ms (brief). A held exclusive lock refuses within the bound. A lock released during the wait is taken. The comment and "never waits" intent are updated: the read still never waits for a real writer beyond the bound. Lock paths and formats unchanged.
- **Risk, concurrency:** a foreign read of a repo with a real writer now costs up to 50 ms before refusing (it refused at once before). That is per locked foreign repo per catalog load. Refusal error kind/message unchanged. No deadlock: the read takes one lock.
- **Risk, persistence / wire formats / public API:** none changed.
- **Critical / Important:** none. Nothing to fix before the gate.

## Remaining work and residual risk

- **Not verified on macOS.** flock semantics differ there. The probe is Linux only.
- **Fork-window margin is measured on one load.** The longest wait the bounded probe observed under spawn load was about 25 ms. A heavier load could lengthen fork-to-exec windows past 50 ms. Watch for spurious `unreadable repo` errors; the bound would then need raising.
- **A real writer costs up to 50 ms per read.** That is a small added latency, not a stall, and it is the trade the brief asked for.
- **No site-level load loop for this path.** The probe measures the same primitive the read calls. No site-level before/after exists for `blockers::read`.
- **Open decision from docket-ivw closed here:** `builds/docket-ivw/report.md` left `blockers.rs:45` as an open question. This change resolves it with option (2) (a shorter bound for shared reads). The coordinator may want to close that note.
- **No new discovered work** beyond the above. No tickets created; no ticket status changed.

## Try it

Not user-facing (Design: none; nothing a user sees changes). No preview, no walkthrough, no browser checks.

## Process

- No child sessions or terminals started. No `hc kill` needed. No `docket question`, `hold`, `release` or `go` run on the real repo.
- The probes ran in `/tmp/2up/` and were not left running; their temporary directories were removed by the probe.
- Commits are local; not pushed; no PR opened.
- Main checkout has uncommitted changes from other sessions (`builds/docket-*/pr.md`, `tickets/…`); not touched.
