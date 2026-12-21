# docket-p9m.19.4: score-only week setup

**Start:** docket and skills start at **2026-12-20 21:27:00 UTC** and end at **2026-12-27 21:27:00 UTC** (exclusive). Dotfiles starts at its **first scored grant at or after 2026-12-20 21:27:00 UTC**, and ends seven days after that grant. The week is the comparison for enforcement under the same merge policy, not evidence for turning enforcement on now.

## Setup

- The installed Docket binary reports revision `40833877aa09603d4933ec455ff2bb578aa23583` (`docket updater identity --json`); the running window uses the same executable inode. That is the merge of #467. Its scorer runs in record-only mode. **No setting was changed; there is nothing to undo.** Grants, rank, merge policy, tickets, and the wait journal format are unchanged.
- Wait history has scored grants and starts for docket and skills. Dotfiles is in the active project config, with prefix `dot`, canonical repo `rpmessner/dotfiles`, and readable cached `origin/HEAD → origin/master`. It takes the same scorer path as the other configured projects. There was no dotfiles grant or start in the dry-run window, so there is no live dotfiles score to verify yet. I did not manufacture a grant or start any work there.
- Added `scripts/collision_report.py`, its fixture tests, and the operator notes in `docs/collision-report.md`. The script reads local records and cached Git objects. It does not refresh refs or contact GitHub. Trial objects are written only to a temporary repository.

## Week-end command

Run this on the machine collecting the scores. Use normal, current cached target refs at read time; the report prints the exact ref tips it used. The command reads the pinned script from Git and does not need the build worktree to survive. It is safe to run early to find the dotfiles start; wait until that start plus seven days for the full three-project comparison. A dotfiles window with no scored grant is `pending`, not empty.

```bash
set -o pipefail
git -C "$HOME/dev/utils/docket" show b275214717da42a4cb635d9729d709ed05abc1a3:scripts/collision_report.py |
  python3 - --docket-root "$HOME/dev/utils/docket" \
    --project docket rpmessner/docket "$HOME/dev/utils/docket" feat/docket-dnc.37.3-split-desk \
    --project sk rpmessner/skills "$HOME/dev/utils/skills" main \
    --project dot rpmessner/dotfiles "$HOME/dev/dotfiles" master \
    --from 2026-12-20T21:27:00Z --days 7 --first-grant dot \
    --scoring-rule docket-467@40833877 --merge-policy merge-strategy@ada53f24
```

`merge-strategy@ada53f24` identifies the merge-strategy baseline (`ada53f24d6a43bf6caacfd64b70748428fa9ce97`, latest spec revision at setup). Wait lines do not identify the writer’s version. If the deployed scoring rule or effective merge policy changes, record the cutover time and run separate periods with `--until CUTOVER` on the first and `--from CUTOVER` on the second, with the correct version labels. Pin each split to its original project week end rather than renewing `--days 7`. Do not re-anchor dotfiles to a later grant if it already started. Do not pool the periods.

## Dry run

Ran the pinned code against live local records with `--from 2026-12-20T20:28:10Z --until 2026-12-20T21:12:00Z`, without `--days` or `--first-grant`. No source problems were reported. The Git pins were docket `40833877`, skills `498a41ff`, and dotfiles `fa5b5746`.

| Project | Conflict heads / distinct PRs | Landed PRs | Send-backs per 100 landed | Tip-merge share | Scored grants / starts | Unknown observations (missing PR roster) | Hypothetical wait: completed / censored; median / p90 |
|---|---:|---:|---:|---:|---:|---:|---|
| docket | 0 / 0 | 0 | missing | missing | 7 / 8 | 2,258 (728) | 0 / 8; missing / missing |
| skills | 0 / 0 | 2 | 0.00 | 2/2 (100%) | 1 / 1 | 842 (317) | 0 / 1; missing / missing |
| dotfiles | 0 / 0 | 0 | missing | missing | 0 / 0 | missing | missing |

- **Conflict audit and misses:** No local conflict send-backs in the interval. No comparable starts to audit, so misses are missing, not zero. The audit fixture proves that a later verdict cannot replace the initial `new` start. Live conflict detection is limited to recorded send-backs; Git tip-merge share measures topology, not the reason for a merge.
- **Idle slots with other eligible work:** Missing for all three projects. **docket-p9m.19.6** tracks the required observations: at each grant or capacity read, capture the clock, slots free before and after ranking, actual grants and occupants, and the eligible candidates not granted and why. Include each candidate’s project, target, collision verdict, and rank and guarantee inputs. Consecutive observations are needed to measure duration. The score-only week would need a counterfactual rank using those inputs; actual free slots alone cannot answer it.
- **Sampled trial merges:** The three docket pair predictions were for `docket-663` against `docket-5de`, `docket-p9m.19.2`, and `docket-sh3.7`. No later candidate PR pin was available by the cutoff, so none could be tried. Skills had no exact launch pair to sample; dotfiles had no scores. **docket-p9m.19.7** tracks a durable join from the verified launch to canonical PR publication, target and pinned head/base SHAs, and subsequent head or target moves with timestamps. The Git objects still need to be available. A build that never publishes must remain separate from one whose pin was missed. The fixture exercised a pair with both heads, which merged cleanly against the tip alone and conflicted after the blocker landed.
- **Earlier context (docket-p9m.7):** docket 26/403 (6.45 per 100; 68% tip merges), skills 9/231 (3.90; 45%), dotfiles 0/133 (0; 33%). The dry run is too short to compare to these figures. Use this full score-only week for the main enforcement comparison.

The coordinator agreed to start the week with the two telemetry gaps marked missing. The real week-end run remains with the coordinator.

## Tests and review

- **RED:** `python3 -m unittest discover -s scripts -p test_collision_report.py` first failed `None != 2` for two distinct conflict heads on one PR. The next fixtures exposed missing wait and audit output, and the trial fixture caught the machine’s global custom merge-driver configuration affecting a naïve replay. A malformed nested wait line later raised `KeyError: 'verdict'` instead of reporting incomplete input.
- **GREEN:** `nice -n 19 timeout 600 python3 -m unittest discover -s scripts -p test_collision_report.py` passed **7 tests**. The CLI fixture covers the first-scored-grant anchor, duration cap, policy labels, and reporting a skipped damaged row. A Git fixture covers landed counts and 0% then 50% tip-merge share. Wait fixtures cover a 300-second estimate, censoring, and legacy unscored history. `docket check` in the main checkout returned valid with no errors and 14 existing warnings. `git diff --check 40833877aa09603d4933ec455ff2bb578aa23583...HEAD` passed.
- **Standards:** No open Critical or Important findings. The script is a read-only report over separate history, merge, and audit sources. No slot lifecycle or product state was added. Review fixed damaged-line reporting rather than letting a journal row abort the report. Review did not assess visual behavior, which this ticket does not change.
- **Spec:** No open Critical or Important findings for this setup slice. All ticket measures are represented, including the two approved telemetry gaps above. Labels are operator-supplied because observations do not carry version IDs; split manually after a cutover. Review did not judge the week’s eventual completeness or future enforcement.
- **Risk:** The load-bearing fact is that trials cannot write to the source repository or invoke its configured merge drivers. The fixture runs a real conflicting trial and asserts the source object tree is unchanged (proof level 4). The dry run exercised the installed offline records read. No live candidate pair was available for a trial. The report neither measures off-machine landings nor detects conflicts fixed without a local send-back.

## Final gate

Commits: `5e85cc3e` (report, fixtures, operator notes) and `b2752147` (damaged observation handling). Passing head: `b275214717da42a4cb635d9729d709ed05abc1a3`. Cached integration tip was still the brief base `40833877aa09603d4933ec455ff2bb578aa23583`, already an ancestor; no fetch or merge was needed.

From `~/dev/utils/docket`:

```sh
timeout 6000 python3 ~/.agents/skills/dispatch/scripts/closeout.py gate docket-p9m.19.4 --gate-timeout 5400 --gate 'nice -n 19 env CARGO_BUILD_JOBS=3 RUST_TEST_THREADS=3 scripts/gate.sh'
```

Recorded command list: `nice -n 19 env CARGO_BUILD_JOBS=3 RUST_TEST_THREADS=3 scripts/gate.sh`. `builds/docket-p9m.19.4/gates.json` records exit 0 at the passing head. Herdr gate terminal `t4sx` exited 0:

```text
check_gate docket-p9m.19.4: ok
gates feat/docket-p9m.19.4-score-week: ok
```

No interactive test sessions, preview, or scratch window were started. Publication belongs to the coordinator.
