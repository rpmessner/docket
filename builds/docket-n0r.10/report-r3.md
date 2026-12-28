# docket-n0r.10: Dispatch replay after the move

Head `f1ad513c9a97e32af781b1f076ba7871603a365f`. Base `3b2a074c235abd938ca3ba306c6e18086bc645a3`. No code change or new commit in this round. The installed Dispatch readers match Docket's existing JSON. I checked that `launch.py` and `closeout.py` match skills commit `71500a8b53f024e6266d5714a2fd179336443508` (PR 407, `sk-04s.9`).

## Evidence

The replay called the installed `launch.py` `stage_rules()` and `design_skip()`, and `closeout.py` `try_it_skip()`. The readers ran the real Docket CLI against two disposable projects. The native Docket window in private headless Sway performed each move. The replay checked the `follows` marker and read **What will happen** from the rendered window.

| Scratch project | Before move | After a matching move | After editing followed settings | Window after the edit |
| --- | --- | --- | --- | --- |
| Harbor Maps | Try it applies. A saved `try_it=never` does not yet change the type's answer. | Try it still applies. | With `try_it=never`, `try_it_skip()` returns `('try_it', 'never')`. With `always`, the skip goes away. | **Design and review run.** Restoring `always` adds Try it back. |
| Ferry Notes | Design applies. A saved `design=never` does not yet change the type's answer. | Design still applies. | With `design=never`, `design_skip()` returns `('design', 'never')`. Restoring `always` requires design again. | **Review and try it run.** Restoring `always` adds design back. |

- Red: both replays exited 1 with the base CLI as the reader. They reached confirmation but still answered `always` after saving `never` on the moved project. Logs: `/var/tmp/docket-n0r.10-move-projects/r3-red.log` and `/var/tmp/docket-n0r.10-move-projects/r3-red-design.log`.
- Green: the head CLI passed both replays, exit 0. The log is `/var/tmp/docket-n0r.10-move-projects/r3-green.log`. The eight captures and OCR output are in `~/dev/utils/docket-worktrees/docket-n0r.10-move-projects/builds/docket-n0r.10/evidence/dispatch-replay/`.
- The six approved before/after pairs and `manifest.json` are unchanged. As recorded in `report-r2.md`, they match the picked 1200 px pictures outside the right-header placeholder text.

## Review notes

- **Standards:** No product or skills files changed. The probe calls the installed readers rather than copying their parsing or skip logic. The worktree is clean.
- **Spec:** The scratch portion of acceptance 11 passed. Readers and **What will happen** agreed for both settings before and after confirmation, including the switch back to `always`. **Not verified:** the owner's end-to-end run on a real project and ticket. That stays for after merge. No build, publication, or real project move ran here.
- **Risk:** The base CLI failed even with a real `follows` marker, which rules out a probe that passes merely because the files exist. The head leaves the type in use until confirmation. The prior round's Foreman fallback dispatch caveat remains unverified. No scratch processes remain. Command terminals: `t9qn`, `t9qr`, `t9qs`. No child Pi sessions.

## Try it

Run the replay from this machine. It starts private headless Sway and creates both projects, their visual tickets, and their factory type under temporary HOME and XDG directories. It does not open your Docket window or read your registry.

```sh
python3 -B /var/tmp/docket-n0r.10-move-projects/replay-r3.py \
  --reader after --scripts ~/dev/utils/skills/skills/dispatch/scripts \
  --evidence /var/tmp/docket-n0r.10-move-projects/try-r3
```

Open `harbor-maps-followed-never.png` and `ferry-notes-followed-always.png` in the output folder. In the visual example, Harbor Maps omits Try it and Ferry Notes includes Design. The console shows the corresponding skip result. This is a native check. There is no preview unit, URL, database, walkthrough JSON, or video.

## Final gate

The unchanged head retains the recorded passing gate in `~/dev/utils/docket/builds/docket-n0r.10/gates.json`. All three commands exited 0 and the final line was `gates feat/docket-n0r.10-move-projects: ok`. No rerun was needed because the code did not change. `docket check` passed again with existing tracker warnings.

```sh
nice -n 19 env CARGO_BUILD_JOBS=3 RUST_TEST_THREADS=3 scripts/gate.sh
python3 -B -m unittest discover -s .agents/skills/verify-merge
nice -n 19 env CARGO_BUILD_JOBS=3 RUST_TEST_THREADS=3 python3 .agents/skills/verify-merge/verify-merge.py ~/dev/dotfiles/agents/claude-hooks ~/dev/utils/skills/pi/house-guard/index.ts
```
