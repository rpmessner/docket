# docket-6fl: Stop the window from polling back to back

## What changed

- A remote snapshot whose route cannot be confirmed is discarded and retried at the existing 10-second interval. Previously the failure looked like a directory-confirmed disconnect, so discovery retried on its next one-second tick. Real reconnects and explicit navigation retain their immediate refresh paths.
- A temporarily unreadable checkout hides its settled pull listing without throwing it away. Recovery keeps the last read and the 60-second poll schedule. Changing the GitHub upstream still invalidates the listing. The existing single-flight guards are intact.
- The model watches requests and check-in files by name. Closing `wait-history.lock` used to wake the full model even when ranking wrote no history. Loop and build-document edits now go to a smaller reader for stages, the drawer, and evidence, not the ticket model.
- Slot ranking reads only new history bytes after its first pass. It still takes the machine lock, observes current data, and appends rank events as before. Each rank reuses the already validated repository for its own question list and does not reopen the anchor checkout merely to identify it.

## Evidence

Private headless Sway, three synthetic Git repositories with 100 tickets each, an 8.42 MB wait-history file, fake `gh` and `hc`, and one remote route whose post-exec confirmation fails. The busy run publishes about 370 loop updates and 73 genuine ticket edits in 65 seconds. Numbers are percentage of one CPU core and decimal MB/s from `/proc/<pid>/io` (`rchar`, not physical disk reads). Both binaries are unoptimized. No owner window, real Herdr server, or forge was used.

| 65-second sample | Background CPU, before → after | Main-thread CPU | Raw reads, before → after | Remote execs/min | `gh pr list`/min, per repo |
| --- | ---: | ---: | ---: | ---: | ---: |
| Idle | 28.2% → 5.0% | 1.83% → 0.95% | 10.58 → 2.71 MB/s | 60.0 → 5.5 | 0.92 → 0.92 |
| Busy builds | 75.7% → 19.6% | 4.40% → 1.94% | 27.19 → 8.64 MB/s | 60.0 → 5.5 | 0.92 → 0.92 |

The remote counts were 65 → 6 per phase. The after calls were about 11 seconds apart: 10 seconds after completion, then the next directory tick. A separate transient checkout-failure case sent four `gh pr list` calls in 17 seconds for the affected repo (14.1/min); after the fix it sent zero in the same interval, with the initial read outside the sample. The normal 65-second run still sent one per repo, and the pull regression test verifies the scheduled tick after recovery.

The trigger counts separate the work. During idle, local snapshot listings fell from 35 to 20. Subtract the 18 before / 20 after slot-lock closes and the full-model reload estimate is 17 → 0. During busy builds it is 231 → 73: the remaining reloads match the genuine ticket edits, not the loop updates. The original full reload rebuilt the shared ticket model, including every configured repo, and took a new local Herdr snapshot. The history trace showed full-file reads for both the pre-lock roster hint and the authoritative read. With the cursor it read 8.42 MB once at warmup; no bytes from that unchanged history were read during the final measured idle phase.

### What the last 5% and 2.71 MB/s are

- Fake `hc` subprocess startup accounts for **2.478 MB/s**: directory discovery at 1 Hz accounts for 1.176, the two local history queries and one live listing per 3-second poll account for 1.086, and remote exec plus post-exec confirmation account for 0.217. Fake `gh` accounts for another 0.054 MB/s. About **0.177 MB/s** remains for docket and other children, including Git. The file trace directly attributes 0.097 MB/s to ticket bodies. Fake-process CPU itself is not included in the window CPU column.
- In the isolation run before removing the duplicate repo reads, disabling ranked slots in scratch config cut idle background CPU from 6.25% to 3.44%. That pins about 2.8 percentage points to the 3-second rank (repository and Git reads, collision facts, and in-memory history replay). Removing same-snapshot reads reduced the trace from about 700 to **300 ticket body reads per rank** and brought final idle background CPU to 5.0%, or 6.0% for the whole window. The local Herdr and machine-discovery polls still run with ranking disabled; this probe did not split their CPU cost further.

Reproduce from the build checkout while the scratch scripts are present:

```sh
PROBE_ASSERT=1 PROBE_TRANSIENT=1 PROBE_TRACE=1 python3 /tmp/docket-6fl-probe.py /tmp/docket-6fl-baseline 17 lost
PROBE_ASSERT=1 PROBE_TRANSIENT=1 python3 /tmp/docket-6fl-probe.py target/debug/docket 17 lost
PROBE_ASSERT=1 PROBE_TRACE=1 PROBE_CHILD_IO=1 python3 /tmp/docket-6fl-probe.py target/debug/docket 65 lost
```

The first command went red on CPU, reads, remote retries, and extra pull listings; the next two passed. Recorded outputs: `hc read t4yk` (65-second baseline), `hc read t50s` (transient failure comparison), `hc read t51n` (slot isolation), and `hc read t51y` (final 65-second run). All private window and compositor processes exited. No Pi test sessions or preview units were started.

## Review notes

- **Standards:** Fixed an Important platform-boundary violation caught by `scripts/guard-text.sh` by moving native file identity into `docket-platform`. The new remote retry rule lives in the existing FSM. Formatting, Clippy, text and platform-boundary checks pass. No open findings.
- **Spec:** Regression tests went red then green for immediate remote retry, pull cache loss on a transient error, the unrelated lock wake, loop updates waking the full model, and redundant ticket validation during question reads. The busy scratch run confirms the triggers and cadences. View and polling intervals are unchanged. No open scope findings.
- **Risk:** The locked history read remains authoritative. Tests cover appends, a provisional tail, truncation, and replacement; the cursor never writes history. The remote test proves a pending read is not overlapped and unconfirmed data does not install. Pull recovery tests prove the cache stays hidden while unreadable and stays on its original poll clock once restored. The question-list path is read-only and still validates the main checkout separately when it is not the caller's repository. No open Critical or Important findings.

## Not verified and follow-up

- Accepted freshness note: a coordinator self-build inferred from a loop edit can show up to three seconds later, on the existing live poll. Stage and document changes do not wait for that poll.
- Native macOS and an installed release build were not measured. Linux ran the native inotify tests and the macOS watcher signal tests. The 5.0% background / 6.0% whole-window idle result is from the unoptimized scratch build, not a promise of a lower desktop reading. If the installed build still misses the target, the next place to measure is the per-tick local Herdr subprocess work and full rank replay that remains even with unchanged inputs.

## Final gate and commits

Passing HEAD: `8a5c0d10c138ccdc1cc1856a77cbc468e9d34e06`; the cached integration tip `40833877aa09603d4933ec455ff2bb578aa23583` is an ancestor. Working tree clean. The main checkout’s `docket check` returned `valid: true`, no errors.

```sh
cd ~/dev/utils/docket
timeout 6000 python3 ~/.agents/skills/dispatch/scripts/closeout.py gate docket-6fl --gate-timeout 5400 --gate 'nice -n 19 env CARGO_BUILD_JOBS=3 RUST_TEST_THREADS=3 scripts/gate.sh'
```

`t525` exited 0: `check_gate docket-6fl: ok`; `gates fix/docket-6fl-idle-cpu: ok`. `builds/docket-6fl/gates.json` records the exact command and passing HEAD.

- `46023635` Keep remote snapshots and pull listings on their poll schedules
- `666c8182` Limit window refreshes to the inputs that changed
- `6ade48d5` Keep file identity checks in docket-platform
- `8a5c0d10` Reuse validated repositories in the slot reader
