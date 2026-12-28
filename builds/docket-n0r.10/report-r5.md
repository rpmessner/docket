# docket-n0r.10: Merge the Install setting

Merge commit `b33cfd7b11bf5d46761247dc56c84c270880d1d8` on `feat/docket-n0r.10-move-projects`. It merges cached `origin/main` at `30602ff23f8e89db94595f1f3fdb112a87aba8cb` into the #648 branch. The only conflict was the imports in `crates/docket-window/src/view/picker/settings/draw.rs`. The resolution keeps #642's Install choices and no-command state, and keeps the move, comparison, return, and History controls. Not pushed.

## Evidence

Captured: 30602ff23f8e89db94595f1f3fdb112a87aba8cb b33cfd7b11bf5d46761247dc56c84c270880d1d8

- Replaced all six before/after pairs and `manifest.json` in `~/dev/utils/docket/builds/docket-n0r.10/evidence/`. The worktree holds the same pairs. All six after images were compared to the picked 1200 px PNGs. Differences are limited to the right-header placeholder text noted in round 4 and #642's **No install command** copy in the three Settings frames. The same Install copy appears in the new base frames. No pixels in the three comparison bodies changed. Bounds: `/var/tmp/docket-n0r.10-move-projects/r5-pixel.log`.
- Focused tests passed: 64 core settings, 64 CLI receipt, 10 CLI settings, 58 project window input, and 15 window settings tests. The last group covers Install choices through preview, save, and reset. It also checks that a project with no Install command offers no edit controls or keyboard edits. Logs: `/var/tmp/docket-n0r.10-move-projects/r5-{core,cli,window,settings-window}.log`.
- The scratch Dispatch replay passed again. Before confirmation, the type ignored a saved `never`. After confirmation, Harbor Maps' Try it and Ferry Notes' Design each followed `never` and then `always`, in agreement with **What will happen**. Log: `/var/tmp/docket-n0r.10-move-projects/r5-replay.log`. Screens: `dispatch-replay-r5/` under the main checkout's evidence folder.

## Review notes

- **Standards:** Combined the imports rather than rewriting either screen. No new source logic in the conflict resolution. The focused suites and `docket check` passed.
- **Spec:** Install's choices and no-command state remain. The move still needs confirmation, and Return to type still disappears after the last move. The new captures show the agreed design with the inherited Install copy. The owner's end-to-end check on a real project and ticket stays for after merge. No real project moved.
- **Risk:** No migration persistence, CLI contract, or merge rule changed in this round's conflict resolution. The scratch Dispatch replay and receipt tests still pass. Actual Foreman dispatch on unreadable-type fallback remains unverified.
- **UX:** The Install description changed in both revisions. The comparison layout, labels, and action are unchanged from the approved pictures except for the known header text. No new dark-theme or high-contrast audit ran.

## Try it

```sh
CAPTURE_SIDE=after python3 -B /var/tmp/docket-n0r.10-move-projects/capture.py /var/tmp/docket-n0r.10-move-projects/try-r5 moved-return moved-last
```

The script seeds scratch projects in temporary HOME and XDG directories and opens private headless Sway. Open the two PNGs in the output folder. Both show **No install command**. Only the first has **Return to type**. The console confirms that clicking that button removed the scratch marker. No browser preview, database, walkthrough JSON, or video. No scratch window remains.

## Final gate

Gate terminal `t1012` exited 0. The receipt at `~/dev/utils/docket/builds/docket-n0r.10/gates.json` records three exit codes of 0 at `b33cfd7b11bf5d46761247dc56c84c270880d1d8` against `30602ff23f8e89db94595f1f3fdb112a87aba8cb`. The last line was `gates feat/docket-n0r.10-move-projects: ok`. Log: `/var/tmp/docket-n0r.10-move-projects/r5-gate.log`.

Commands recorded in order. Home paths are shown with `~`:

```sh
nice -n 19 env CARGO_BUILD_JOBS=3 RUST_TEST_THREADS=3 scripts/gate.sh
python3 -B -m unittest discover -s .agents/skills/verify-merge
nice -n 19 env CARGO_BUILD_JOBS=3 RUST_TEST_THREADS=3 python3 .agents/skills/verify-merge/verify-merge.py ~/dev/dotfiles/agents/claude-hooks ~/dev/utils/skills/pi/house-guard/index.ts
```

The worktree is clean. Command terminals for coordinator cleanup: `t1009`, `t100j`, `t1012`, `t1013`, and `t1014`. No child Pi sessions.
