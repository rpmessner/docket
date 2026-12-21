# docket-p9m.19.6: capacity snapshots

**Ready for publication at `429424539dd33095eb243e3a71d20dccbfd94853`.** The branch now includes integration tip `333b2cb8be7d71d994eeb29c31d0e04ad93fee72`. #470 is already merged, so this PR no longer stacks on it. The integration merge also keeps #487's launch-to-PR reader alongside this report's capacity reader.

## What changed

A successful capacity read records slots free before and after rank, occupants, actual grants, and candidates with their target, verdict, rank and guarantee inputs, and any exclusion. On score-only reads, the report compares actual grants with a run of the same admission ranker, including claims from earlier hypothetical grants in that read. The comparison does not carry those claims into later reads. Actual grants, slot policy, and merge policy are unchanged. If any project is under enforcement, the report counts actual coverage but does not invent a score-only counterfactual.

Version 2 writes one snapshot row per contiguous run of identical machine snapshots. An unchanged read extends that row with a one-byte time delta. It still appends a byte, not a full snapshot, and the report retains exact sample counts. A changed snapshot, gap over six seconds, UTC rollover, or 64 KiB run limit starts a new row. The report reads both versions and does not infer idle time during downtime or before data collection.

The capacity files live beside `wait-history.jsonl`, not in slot-state replay. The writer reads at most 64 KiB from today's capacity file. It keeps the current UTC date and the previous 13 dates, pruning older capacity files on the first write of a new date. The hard cap is 128 MiB per version 2 day, or 1.75 GiB over 14 full days. A failed telemetry write does not block a grant. Ordinary wait events and the integration branch's incremental reader are unchanged.

## Evidence

- RED: the original Python fixture failed on three missing idle slot-seconds and a missing replacement grant. The compact-run fixture then failed on missing coverage. `cargo test -p docket-core --locked --test capacity_history` failed before the writer changes because it found no run and an expired file still existed.
- GREEN: `python3 -m unittest discover -s scripts -p 'test_collision*.py'` passed **19** after the #487 merge. It checks exact counts across varied sampling intervals, window clipping, downtime, malformed records, and separate enforced and score-only coverage. The first integrated Python run hit a transient `objects/maintenance.lock` race in #487's retarget test; the identical rerun and final gate passed. No change to that fixture.
- In the same isolated environment, `cargo test -p docket-core --locked --test capacity_history` passed **2**, including byte-for-byte run extension and retention on the first write at UTC rollover. `cargo test -p docket-cli --no-default-features --locked --test slots` passed **58**. Actual score-only grants remained unchanged while the counterfactual chose disjoint work. The enforced fixture recorded the actual collision exclusion and no counterfactual. A saturated daily file and an unwritable stream both left real grants intact. Focused Clippy and `git diff --check` passed. `docket check` in the main checkout returned valid with no errors.

### Paired day measurement

`nice -n 19 timeout 600 python3 .pi/capacity-day.py` in this worktree compares the same synthetic day in both formats: three projects, 9–12 candidates and 3–6 occupants per read, hourly grant changes, and 28,800 reads at 3 s. A midnight sample closes the last interval. Each of five replays per format checked exact counts, 86,400 covered seconds per project, and the expected replacement grants.

| Format | Bytes per day | Snapshot rows | Warm replay wall time | Process CPU |
| --- | ---: | ---: | ---: | ---: |
| Version 1 | 85,659,792 | 28,800 | 0.871–0.976 s | 0.846–0.919 s |
| Version 2 | 955,919 | 312 | 0.252–0.267 s | 0.250–0.265 s |

The paired day used **98.9% fewer bytes**, about **0.91 MiB**. Peak process RSS was 18,092 KiB. This measures the report's warm parsing and aggregation, not cold disk or the live window's CPU. No deployment or real sampling day was run.

## Review notes

- **Standards: Ready.** The snapshot and retention code stay outside slot lifecycle replay. Integration initially introduced a second collision history scan for the counterfactual. The report and admission rank now share the same prepared inputs. Clippy found test and type issues during the build; none required a lint exception. UI rendering is out of scope.
- **Spec: Ready.** Per-read facts still reconstruct exactly from compact runs. Retention deletes only old dated capacity files on the first write. Real grant and counterfactual fixtures distinguish score-only and enforced reads. This does not backfill the early pilot or forecast an alternate timeline of build activity.
- **Risk: Ready.** Proof level 4: the real CLI still grants when telemetry cannot write or the daily limit is reached. The journal tests show that the writer appends without rewriting earlier bytes, and prunes only its own dated files. Same-read hypothetical pins live in discarded state. No open Important or Critical findings. The offline report still depends on actual sampled coverage, and retention makes older capacity history unavailable unless copied before it expires.

## Final gate

Implementation commits: `2b263328`, `54a5ed35`, `4381dcc3`, `42942453`. Integration merges resolved admission rank at `53ea16a7` and the two report readers at `99334763`. The latest merge `07700082` brings in `333b2cb8`.

From the main checkout, `timeout 6000 python3 ~/.agents/skills/dispatch/scripts/closeout.py gate docket-p9m.19.6 --gate-timeout 5400 --gate '<command below>'` recorded this exact command in `gates.json`:

```sh
nice -n 19 env -u HC_SCOPE -u HC_SOCKET -u HC_TERMINAL_SOCKET -u HC_SESSION -u HC_TERMINAL_ID -u WAYLAND_DISPLAY -u DISPLAY HOME=/tmp/docket-p9m-19-6.oHOtfo82/home XDG_RUNTIME_DIR=/tmp/docket-p9m-19-6.oHOtfo82/runtime XDG_CONFIG_HOME=/tmp/docket-p9m-19-6.oHOtfo82/config XDG_DATA_HOME=/tmp/docket-p9m-19-6.oHOtfo82/data XDG_STATE_HOME=/tmp/docket-p9m-19-6.oHOtfo82/state CARGO_HOME=~/.cargo RUSTUP_HOME=~/.rustup MISE_DATA_DIR=~/.local/share/mise MISE_CONFIG_DIR=~/.config/mise PATH=~/.cargo/bin:/usr/sbin:/usr/bin:/bin CARGO_BUILD_JOBS=3 RUST_TEST_THREADS=3 scripts/gate.sh
```

Terminal `t56d` exited 0 at the clean, pinned HEAD `429424539dd33095eb243e3a71d20dccbfd94853`:

```text
check_gate docket-p9m.19.6: ok
gates feat/docket-p9m.19.6-capacity-snapshots: ok
```

The private HOME, PATH and runtime used for the final gate expose no real `hc`. I stopped the first unisolated run on the coordinator's notice; docket-nwi.31 owns the pre-existing test notifier issue. Two early sandbox probes failed on tool startup or mount-namespace ownership. The passing gate avoids those changes and uses the same environment as the prior passing isolated gate.

No preview, scratch window, or interactive test agent was started. Command terminals have exited: `t539`, `t53c`, `t53d`, `t53f`, `t53h`, `t53m`, `t53n`, `t53v`, `t53x`, `t546`, `t54f`, `t54g`, `t54k`, `t54n`, `t54p`, `t54z`, `t551`, `t559`, `t569`, `t56b`, and `t56d`. Publication belongs to the coordinator.
