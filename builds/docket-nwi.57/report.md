## Summary

Command line slot reads (`docket capacity`, `docket ready --go`, the wait report) no longer parse the whole 660 MB slot history. `History::read_replay` returns the same lines in the same order as `History::read`. It cuts down the collision payloads a replay can never read, and it resumes from a derived checkpoint, so a read parses only what was appended since the last one. `ready --go` now takes 0.5 s and 157 MB, down from 3.1 s and 2.2 GB. `capacity` stays above 1 s for a different reason: see Evidence.

Cause. Of the 228,391 lines, 224,218 (98%) are `collision` events. They hold 658.5 MB of the 661.6 MB (99.5%), at about 2.9 KB a line. Each carries the full verdict, with about 35 sibling blockers (source plus 40-character head) and the footprint paths. A new line is written whenever any sibling's head moves. About 60-70k a day were written on 2026-12-21 to 12-23, and only 104,556 of the 224k payloads are distinct, so deduplication would not have helped. The 3 KB size is not the read cost on its own: the old read parsed every line into a 744-byte `WaitLine` with a 224-byte observation inline, which came to about 2.2 GB.

Changes (commits a952c609, ad4f6d35):
- `slots/history/summary.rs` (new) holds the thinning and the checkpoint.
  - Thinning never removes or reorders a line, because replay identifies grants by line number (`replayed_grant_id`, `previous_attempt`, `last_start_index`, `pin_retirements(len)`).
  - A replay reads a collision observation only in these cases: the newest one per ticket (`previous`, `journal.latest` and `handoff`), the newest one as of each `startable` line (`before_round`), and `target` and `handed_off_head` on every line. Every other observation is cut to those two fields. Footprint, verdict, overlaps, tip and roster time are dropped.
  - The checkpoint is `wait-history.summary.jsonl` beside the history. It is a derived cache holding the thinned lines up to a byte offset. It is used only if the SHA-256 of the history's first and last 64 KiB before that offset still matches, and is rewritten after 4 MiB of growth. A replaced, truncated or corrupt history falls back to a full read. The cache is best-effort: write failures are ignored.
- `history.rs`: `read_replay()` added. `read()` and `Cursor` are unchanged, so the window's incremental read is untouched. `WaitLine.collision`, `collision_roster`, `admission` and `collision_hold` are now `Option<Box<..>>`. A line shrinks from 744 to about 270 bytes, which brings resident memory under 200 MB.
- Callers switched to `read_replay`: `docket-cli/src/slots.rs` (the three `.read()` calls at lines 129, 453 and 491) and `wait_report.rs`.
- Lines touched in `slots/reading*` (siblings docket-c9s.6, c9s.7 and xg4.49):
  - `reading.rs` lines 315, 514, 1953, 2094, 2423, 2613, 2629 and 2654: `Box::new`, `as_deref` and `.map(Box::new)` for the new types, nothing else.
  - `reading/collision_model.rs` line 1007: `as_deref`.
  - `collision.rs` line 193: `RosterMark::clone(mark)`.
  - `capacity.rs` line 445: `as_deref`.

## Evidence

All numbers are on copies of the live file (661,575,802 bytes, 228,391 lines), taken with `XDG_DATA_HOME` pointed at a scratch folder. The machine was busy with sibling builds. `peak` is `ru_maxrss`.

| Command | Before (installed docket) | After, warm | After, first run |
| --- | --- | --- | --- |
| `ready --go --json` | 3.12 s wall, 3.05 s CPU, 2217 MB | **0.51 s wall, 0.44 s CPU, 157 MB** | not measured |
| `capacity --json` | 8.1-11.0 s wall, 8.8-11.1 s CPU, 2244 MB | 3.56 s wall, 4.23 s CPU, **195 MB** | 6.8 s wall, 195 MB (builds the 71 MB checkpoint) |

- **Output is identical.** I ran the installed docket and the new binary on separate copies at the same time and diffed the JSON.
  - `ready --go --json`: no difference.
  - `capacity --json`: no difference on one run. On another run the diff was only `at` and `expires` on one grant, 12 s apart. That is the wall clock of two separate runs, not a different decision.
- **`capacity` misses the under-1-second target, and history is not the cause.**
  - With the history cut to 2,000 lines (no collision lines), the same command takes 3.4 s wall and 4.2 s CPU.
  - Instrumented, `Machine::read` spends 2.6 s of 2.75 s in `self.projects(..)`, before the history read and rank. History read plus rank now costs about 0.3 s (231 ms read, 77 ms rank).
  - `ready --go` does not go through that path, which is why it is fast.
  - This is discovered work (see Remaining work). I did not change it, because it is outside the history read.
- **verify-slots passes** (`timeout 900 bash .agents/skills/verify-slots/verify-slots.sh`, exit 0). State and step counts are unchanged from the skill's table: 190/800, 70,032/464,796, 3,884/18,628, 820/5,270 and 358/1,658, plus the three `slot_lock` tests. Replay and ranking code are unchanged, so I ran no seeded edits.
- **Tests added** in `crates/docket-core/tests/history_replay.rs` (4, all pass):
  - Every line is kept, in order. Only superseded observations are cut. The newest one per ticket, the newest as of a `startable` line, and `target` and `handed_off_head` on every line are kept.
  - Checkpoint plus tail equals a from-scratch read, including a cut-short last line.
  - A replaced history ignores a stale checkpoint.
  - Two writers appending 200 lines each at once lose no lines.
- **Final gate** passed at HEAD `ad4f6d35`:
  `cd ~/dev/utils/docket && timeout 3600 python3 ~/.agents/skills/dispatch/scripts/closeout.py gate docket-nwi.57 --gate-timeout 3300 --gate 'nice -n 19 env CARGO_BUILD_JOBS=3 RUST_TEST_THREADS=3 scripts/gate.sh'`
  returned `gates fix/docket-nwi.57-history-read: ok`. The first attempt, at a952c609, failed clippy on the new module (`.ok()` is disallowed, indexing, arithmetic). I fixed that in ad4f6d35 and reran.
- Live history and checkpoint: nothing was deleted or rewritten. The live file was only copied.

## Merge Danger

Medium, as the ticket says: slot grants are worked out from this file.
- **What protects it.** Thinning drops only observation fields that no consumer reads, and it never removes or reorders a line. The `slots/reading*` consumers (`previous`, `collision_waits`, `rosters`, `collision_past`, `replay_attempts`) were read to establish this. The proof on real data is the identical `ready --go` and `capacity` output on the live copy, and verify-slots has the same counts.
- **If a replay starts reading another field of an older observation**, this read would silently hide it. The doc comment on `slots/history/summary.rs` states the rule. The test `the_replay_read_keeps_every_line_and_what_a_replay_reads_of_it` pins it. Any change that reads a non-newest observation's footprint, verdict or overlaps must change `thin`.
- The checkpoint is a cache only. If it is lost or invalid, the read is a full one, about 7 s and 195 MB, and the cache rebuilds.
- Boxing four `WaitLine` fields is a type change. Serialized lines are unchanged: the format is the same JSON.
- The new file `wait-history.summary.jsonl` is about 71 MB on the live history.

## Review notes

**Standards.**
- `cargo clippy --workspace --all-targets -D warnings` is clean after fixing the disallowed `.ok()`, indexing and arithmetic. `cargo fmt` was run. The new code is a small module with one purpose.
- One open style point: the `Thinner` type is `pub` only so tests can reach `summary::read`.

**Spec.**
- Slot decisions and order are unchanged (identical output, same model counts).
- The slot-week history (to 2026-12-27) stays readable, because no line is removed or reordered.
- No deletion or compaction of old lines happened. The window's `Cursor` is unchanged.
- "Write smaller lines" was not done: it would change what the writer logs. It is the follow-up below.

**Risk (persistence, wire format, concurrency).**
- Wire format: the JSONL line format is unchanged.
- Checkpoint integrity: it is keyed by a length plus a hash of the head and tail of the covered prefix. A history rewritten in place in the middle, without changing its first or last 64 KiB, would be missed. The file is append-only by design and `append` never rewrites, so I accepted this.
- Concurrent readers write the checkpoint through a temp file and an atomic rename, so the last rename wins. No reader waits on another, and nothing takes the machine lock.
- A reader that sees a partial last line includes it, as the full read does, but does not checkpoint past it.

**Unverified.**
- I did not run `verify-collisions`. It covers admission and collision grants, and I only boxed those fields without changing logic. The workspace gate, including the CLI slot and collision tests, passed.
- I did not measure the first `ready --go` on a cold checkpoint.
- The window (`docket-window`) still holds the full lines through `Cursor`, so its memory is unchanged apart from the boxing saving.

## Remaining work and discovered work (for the coordinator to file)

1. `capacity --json` still takes about 3.4 s wall and 4.2 s CPU with a tiny history. 2.6 s of it is in `Machine::projects(..)` in `crates/docket-cli/src/slots.rs`, a per-project read before the rank. That is outside this ticket but is why the under-1-second target for `capacity` is not met.
2. The writer's collision lines (about 3 KB each, 60-70k a day) still grow the file about 15 MB per 2.5 hours. A follow-up could write the superseded detail smaller, for example blockers as sources only. I did not propose pruning. The checkpoint rewrite, about 71 MB every 4 MiB of growth, will be a cost to watch if growth stays at that rate.
3. Scratch copies of the live history are in `/tmp/claude-1000/s/722432351543/scratchpad/live/` (about 4 GB in total, on tmpfs). The coordinator can remove them at retire.

Final gate output: `gates fix/docket-nwi.57-history-read: ok`. Passing HEAD: `ad4f6d35`.
