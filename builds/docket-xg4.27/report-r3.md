# Withdrawn questions: Ledger correction

**Ready for coordinator close-out.** The withdrawn row now follows the picked pictures, not the ordinary Answered grid. It starts at the list edge with the title, then shows the ticket, muted Withdrawn pill, withdrawal date and chevron. The pictured title fits on one line at both widths. When a longer title wraps, the metadata stays on the first line. Ordinary Answered rows keep their columns; disclosure, evidence navigation, filters and counts are unchanged from round 2.

Commit: `0c05199aaa38bad0189477cd7435232868a03738`. The worktree is clean. Nothing pushed.

## Evidence

Captured: 9d4c274f6ca2c06c0f2a86c626ce7ad56c5a7cfc 0c05199aaa38bad0189477cd7435232868a03738

All eight pairs were recaptured using the same native GPUI fixture: before on the exported integration tip with its own Cargo target, after on the committed head. Paths are `builds/docket-xg4.27/evidence/compare/<key>/{before,after}.png` in the main checkout.

| Approved key | What to check |
| --- | --- |
| `compact-1198-dark`, `compact-658-light` | Full title begins at the list edge and shares a single line with its metadata. |
| `expanded-1198-dark`, `expanded-658-light` | Same header; indented details and the Recommended pill beside its option. |
| `filtered-1198-dark`, `filtered-658-light` | Same flat row, the only result under Withdrawn; Answered still reads five. |

The supplemental `questions-1198-dark` and `questions-658-light` pairs show the withdrawn card gone from the empty Questions queue. The before version has no withdrawn row or filter in Answered, so those before panels show All. All eight final after captures match the reviewed after captures byte-for-byte.

- **RED:** `timeout 600 nice -n 19 env CARGO_BUILD_JOBS=3 RUST_TEST_THREADS=3 /usr/sbin/mise exec -- cargo test -p docket-window --locked withdrawn_ledger -- --nocapture` failed both layout tests on the previous head. The title began 158 px into the list, not at its edge, in both the pictured-title and long-title cases.
- **GREEN:** the same focused run passed. Then `timeout 600 nice -n 19 env CARGO_BUILD_JOBS=3 RUST_TEST_THREADS=3 /usr/sbin/mise exec -- cargo test -p docket-window --locked input_tests::answered -- --nocapture` ran with `DOCKET_LEDGER_SHOTS` set and passed all 12 tests, including both sizes in both themes, long-title wrapping, expand/collapse, evidence navigation and the existing 500-row history test.
- **Tracker and tree:** `docket check` in the main checkout returned `valid: true` with existing queue warnings. `git diff 9d4c274f6ca2c06c0f2a86c626ce7ad56c5a7cfc...HEAD --check` passed. No scratch Docket window remained. No test agents were started; finished command terminals: `t3tb`, `t3tc`, `t3tf`, `t3th`, `t3tm`, `t3tn`.

## Review notes

- **Standards — ready.** Withdrawn layout now has its own renderer rather than branching through each cell of the ordinary grid. Selection, focus and disclosure reuse the existing hooks. No lint exceptions or config changes. No open Critical or Important findings.
- **Spec — ready.** Compared all six captures to the approved Ledger images. The title, pill, date and chevron follow the same horizontal grouping and row height; the fictional `test-1.3` is shorter than `harbour-3`. Expanded evidence and the joined All/Withdrawn controls keep their previous treatment. No new typography, color, density or affordance issues in the header. Unpictured surfaces, including Waiting for evidence and the All-count copy suggestion, were left alone.
- **Risk — ready.** No record, persistence, wire, API or concurrency change in this round. Withdrawal dates no longer influence the ordinary answer date column width. Rendered tests exercised history restoration, keyboard disclosure and evidence open/back. Screen-reader announcements and layouts below the requested widths were not separately tested.
- **Remaining:** no build work within the approved Ledger scope.

## Final gate

The cached integration tip `9d4c274f6ca2c06c0f2a86c626ce7ad56c5a7cfc` was already in HEAD. From `~/dev/utils/docket`:

```sh
timeout 3600 python3 ~/.agents/skills/dispatch/scripts/closeout.py gate docket-xg4.27 --gate 'nice -n 19 env CARGO_BUILD_JOBS=3 RUST_TEST_THREADS=3 scripts/gate.sh'
```

The sole recorded command ran in `~/dev/utils/ledger` and exited 0. `gates.json` pins passing HEAD `0c05199aaa38bad0189477cd7435232868a03738`.

```text
check_gate docket-xg4.27: ok
gates feat/docket-xg4.27-withdrawn-ledger: ok
```

## Try it

After installation, select a project with a withdrawn question and open **Answered → All**. Look for the Withdrawn pill on a full-width row. Expand it to see the options and evidence, then choose **Withdrawn**. The tab's answered-only count should stay the same.

Or replay the fictional native fixture without installing:

```sh
cd ~/dev/utils/ledger
shots=$(mktemp -d)
timeout 600 nice -n 19 env CARGO_BUILD_JOBS=3 RUST_TEST_THREADS=3 DOCKET_LEDGER_SHOTS="$shots" /usr/sbin/mise exec -- cargo test -p docket-window --locked capture_withdrawn_ledger
printf 'Captures: %s\n' "$shots"
```

The fixture seeds a temporary checkout and writes PNGs at both approved sizes. Docket is not registered with devserve; the brief calls for no browser checks. There is no preview unit, owner, URL, database, walkthrough JSON or video.
