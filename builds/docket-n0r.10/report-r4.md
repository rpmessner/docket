# docket-n0r.10: Merge main and keep settings history

Merge commit `f58b03156c29b32571903766e3157516bec86a9f` on `feat/docket-n0r.10-move-projects`. The main parent is `5147a8d6492cb21d91028c12e933b669b0d3845c`, which includes #631 and #634. Fetch failed with GitHub SSH `Permission denied (publickey)`. I used the cached `origin/main`, which already held both merges. Not pushed.

## What changed

- Kept the move comparison, confirmation, and return alongside #631's version history, restore, and conflict handling. A successful move or return appends a settings history version with its reason. Restoring a settings version does not change which source the project follows.
- Move, return, and settings edits share the project's edit lock. The move still publishes `follows` after the imported settings and old build copies. If publishing or removing the marker fails, the history entry is rolled back.
- `repo rules`, `pull show`, and review routing now read the document metadata together with #631's effective rules. This keeps the imported protected folders and the stricter values used during overlapping settings edits.

## Evidence

Captured: 5147a8d6492cb21d91028c12e933b669b0d3845c f58b03156c29b32571903766e3157516bec86a9f

- Replaced all six before/after pairs and `manifest.json` in `~/dev/utils/docket/builds/docket-n0r.10/evidence/`. The worktree evidence holds the same pairs. Pixel comparison with the picked pictures found differences only in the right header where the prototype said **Example project**. Every other pixel matched in each of the six 1200 px crops. Bounds: `/var/tmp/docket-n0r.10-move-projects/r4-pixel.log`.
- The native replay moved Harbor Maps and returned it to type. The marker disappeared. History then showed **Returned to project type** and **Moved from project type**. See `r4-history-with-move-and-return.png` in the main checkout's evidence and `/var/tmp/docket-n0r.10-move-projects/r4-capture.log`.
- The new history test went red before the fix. History showed only the first move, omitting the return and second move. It passed with the existing settings suite: 64 core settings tests, including 8 move tests. The focused runs also passed 64 CLI receipt tests and 58 project window tests. Clippy passed with warnings denied. Logs: `/var/tmp/docket-n0r.10-move-projects/r4-{history-red,settings,cli,window2,clippy3}.log`.
- The acceptance 11 scratch replay passed again with the installed Dispatch readers. Before confirmation, the old type ignored a saved `never`. After confirmation, Harbor Maps' Try it and Ferry Notes' Design each followed `never` and then `always`. The window's **What will happen** agreed. Screens: `dispatch-replay-r4/` under the main checkout's evidence. Log: `/var/tmp/docket-n0r.10-move-projects/r4-replay.log`.

## Review notes

- **Standards:** Retained the settings and move state machines. Resolved the write-lock conflict in favor of #631's existing per-project lock, not a second lock for the same files. The short-window and history input tests passed.
- **Spec:** All six approved states remain intact and the history entries render in the existing History pane. No skills files changed. Acceptance 11's run on an owner's real project and ticket is **not verified** and stays for after merge. The round 3 caveat about actual Foreman dispatch on unreadable-type fallback remains unverified.
- **Risk:** `settings/store/migration.rs:386` records a new version before switching the marker and rolls it back on an I/O failure. The failed-marker test verified that a failed move leaves neither an active marker nor a history entry. `settings/store.rs:602` reads the document and effective rules together so callers do not drop the conflict policy or imported folders. These checks do not simulate power loss. No open Critical or Important findings in this round.
- **UX:** The comparison columns, stage rows, and Confirm placement still match the approved light frames. The blocked state names the mismatch without relying on color. The History pane records move and return without adding a new control. No dark or high-contrast audit ran.

## Try it

Run the native scratch replay from this machine. It seeds disposable Git projects and settings under temporary HOME and XDG paths and uses private headless Sway. It does not open your window or read your project registry.

```sh
R4_HISTORY_CHECK=1 CAPTURE_SIDE=after python3 -B /var/tmp/docket-n0r.10-move-projects/capture.py /var/tmp/docket-n0r.10-move-projects/try-r4 moved-return moved-last
```

Open `r4-history-with-move-and-return.png` in the output folder. You should see both reasons in History. Open `after-moved-last-1600.png` to see ordinary Settings with neither the return button nor the move banner. There is no browser preview, database, walkthrough JSON, or video. No scratch window is left running.

## Final gate

Gate terminal `t9rw` exited 0. The receipt at `~/dev/utils/docket/builds/docket-n0r.10/gates.json` records three exit codes of 0 at `f58b03156c29b32571903766e3157516bec86a9f` against `5147a8d6492cb21d91028c12e933b669b0d3845c`. The last line was `gates feat/docket-n0r.10-move-projects: ok`. Log: `/var/tmp/docket-n0r.10-move-projects/r4-gate.log`.

Commands recorded in order. Home paths are shown with `~`:

```sh
nice -n 19 env CARGO_BUILD_JOBS=3 RUST_TEST_THREADS=3 scripts/gate.sh
python3 -B -m unittest discover -s .agents/skills/verify-merge
nice -n 19 env CARGO_BUILD_JOBS=3 RUST_TEST_THREADS=3 python3 .agents/skills/verify-merge/verify-merge.py ~/dev/dotfiles/agents/claude-hooks ~/dev/utils/skills/pi/house-guard/index.ts
```

`docket check` passed with existing tracker warnings. The worktree is clean. Command terminals for coordinator cleanup: `t9rb`, `t9rc`, `t9rd`, `t9rj`, `t9rn`, `t9rt`, `t9rw`, `t9rx`, and `t9ry`. No child Pi sessions.
