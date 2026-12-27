# docket-cfm report, round 3

## Root cause
The gate runs with `TMPDIR=/var/tmp`, and `/var/tmp` is btrfs on this machine. On btrfs, `stat` on a file in the `@` subvolume returns an anonymous device number (`0:34` here), while `/proc/locks` prints the superblock's device (`00:20`). `find_orphan_fd_holders` compared each fd's `stat` device and inode with the `/proc/locks` id, so the two never matched. The live `sleep` that kept the lock fd after the `flock` starter exited was never found, and `inspect` fell back to the exited recorded pid. That gives the empty holder in `gate-fail-4.log`. Under the default `/tmp`, which is tmpfs, `stat` and `/proc/locks` agree, so the test passed whenever `TMPDIR` wasn't `/var/tmp`. The cause was not load, a race, PID reuse or a wrong scan order. It fails on every run when the lock file is on btrfs. A real gate whose lock sits on btrfs and is held by an orphan was misreported the same way. `read_gate_lock_fds` used the same `stat` id, so the "non-flock process holds the gate lock" match in `analyze` was affected too.

## What changed (commit 6f8b481c, all in `crates/docket-platform/src/gate_locks.rs`)
- **Fix:**
  - New `fd_lock_ids` builds a per-fd id set: the `stat` id as before, plus every `lock:` line in `/proc/<pid>/fdinfo/<fd>`. Those lines use the same `major:minor:inode` format as `/proc/locks`. I checked this against a real btrfs lock.
  - `read_gate_lock_fds` and the orphan scan both use that set.
  - `find_orphan_fd_holders` moved into `model` with an injected `fd_locks` reader, so it can be tested with a fake proc table. New `parse_fdinfo_locks`.
- **Unit tests at the seam:**
  - `fdinfo_lock_lines_use_the_proc_locks_device_format` parses a real fdinfo sample.
  - `orphan_scan_finds_the_live_process_when_the_recorded_holder_is_gone` has the recorded holder gone, a live process holding the fd, a waiter excluded, and a differing `stat` id.
  - The existing `analyzer_resolves_orphaned_holder_via_fd_fallback` already covers `analyze`.
- **Integration tests:**
  - Both `inspect` tests now use `scratch_dir()`, a temp dir under `/var/tmp` when it exists. That puts the btrfs case in every run, not only under the gate's `TMPDIR`.
  - The sibling `gate.sh without flock` test got the same pid-based wait and report. The script runs `sleep 30 &`, writes `$!` to a file, then waits. The test polls for `holder.pid == sleep pid`, kills that pid in cleanup, and prints the `inspect` result on failure. The fixed 150 ms sleep is gone.

## Before / after
- **Before** (HEAD of round 2, `cargo test -p docket-platform --features client --lib gate_locks`):
  - With `TMPDIR=/var/tmp`, `live_orphaned_holder_is_resolved_via_proc_fd` fails, with the same `inspect` result as the publish log (holder pid = exited flock, empty command, no worktree).
  - With `TMPDIR=/tmp`, it passes.
  - I ran it once per `TMPDIR` value. The failure is deterministic, not a rate.
- **After:**
  - `TMPDIR=/var/tmp`: 13/13 `gate_locks` tests pass.
  - The full `docket-platform` lib binary (52 tests, all in parallel, `RUST_TEST_THREADS=3`) ran 20 times in a row under 64 `yes` burners at nice 19, with `TMPDIR=/var/tmp`. Load was already 13-20 before the burners. Result: **0/20 failed**, and every log shows 52 passed.
- **New unit test failing before the fix:** the unit test calls the new `find_orphan_fd_holders` seam, so it can't compile against the old code. The pre-fix failure is the integration test above, which fails on the old scan. I can't claim the unit test itself went red before.
- **`gate_slot.py`:** I didn't run `gate_slot.py` separately. The root cause needs only `TMPDIR=/var/tmp` (btrfs), not load or `gate_slot.py`.

## Correction to rounds 1 and 2
`gate_locks` is compiled only with the `client` feature. These commands therefore ran **0 tests**:
- `cargo test -p docket-platform --lib gate_locks`
- `cargo test -p docket-platform --lib` (package alone)

This includes the brief's own gate command. In round 2 my "0/20 under load" loop and my clippy run used a package-only binary and never compiled that test. The workspace gate unifies features, so `scripts/gate.sh` did run it. That is why round 2's gate passed while the local loop proved nothing. This round every check passes `--features client`. The `docket-platform` command in the brief's gate list is still vacuous; I added a fifth gate with `--features client`. Someone should decide whether to fix that command in the ticket.

## Gates
All at HEAD 6f8b481c. Clippy (`-D warnings`, `--features client --all-targets`) and `cargo fmt --check` are clean. The command, run from `~/dev/utils/docket`:

`timeout 7500 python3 ~/.agents/skills/dispatch/scripts/closeout.py gate docket-cfm --gate-timeout 7200 --gate '<c1>' … --gate '<c5>'`

The five gates, in order, each prefixed `nice -n 19 env CARGO_BUILD_JOBS=3 RUST_TEST_THREADS=3`:
1. `scripts/gate.sh`
2. `cargo test -p docket-platform --lib gate_locks`
3. `cargo test -p docket-cli --bin docket slots::window`
4. `cargo test -p docket-window --lib mermaid`
5. `cargo test -p docket-platform --features client --lib gate_locks`

Result: `gates fix/docket-cfm-load-flakes: ok`, exit 0. This one run is the recording of the listed gates at the final head, so I didn't repeat it as a separate command.

## Review notes
- **Standards:** clean; no `#[allow]`, no discarded errors (the clippy `disallowed_methods` rule on `.ok()` forced `if let` chains in the test).
- **Spec:** root cause found and fixed in product code as you cleared. The sibling test has the same pid-based wait.
- **Risk (gate-holder reporting):**
  - The scan now unions two id sets per fd. It can only add matches, so a holder found before is still found. A false match needs another process with an fd whose `fdinfo` lists a lock on the same device and inode as a waited lock, which is the same file.
  - Cost: one more `fdinfo` read per fd per process, only when a waited lock's recorded holder is gone. The scan already stat'ed every fd, so it's the same order.
  - `fdinfo` `lock:` lines need kernel support; where absent, behaviour is the old `stat` match.
  - A pid now appears once per matched lock id (it used to `break` after the first match); `resolve_lock_holder` takes the first live pid, so the result is unchanged.
- **Unverified:** I ran no reproduction under `gate_slot.py`. I can't confirm the three earlier publish failures all had the same cause. The first two logs (`sleep 5` and `sleep 30` text mismatches) may have been this bug too, since the fallback gives an empty command. That is plausible but unconfirmed.
- **Not verified on other filesystems:** I only tested btrfs and tmpfs.
- **Open from earlier rounds:** the `cfg!(test)` 60 s mermaid draw deadline in `crates/docket-window/src/mermaid/native.rs` (a product file) still needs your sign-off.

## Commits
Round 1: 63f05f84, 14c8c259, 3517c5aa. Round 2: 44a22f09. Round 3: 6f8b481c. The main merge (`8de17261`) and publish commit (`be88fbf6`) are kept.

## Terminals and processes
Gate terminal t8hd exited 0. The burners are stopped (`pgrep -x yes` = 0). I killed no terminals.
