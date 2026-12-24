# Brief: docket-1ph.14

## This build
- Ticket: docket-1ph.14
- Coordinator: Herdr terminal t5cg
- Worktree: ~/dev/utils/docket-worktrees/docket-1ph.14-backlog-epics on feat/docket-1ph.14-backlog-epics
- Main checkout (ticket repo): ~/dev/utils/docket
- Build name (launch owner): docket-1ph.14-backlog-epics
- Base: 4fc30a0a4fac113f7a7e3be7c8569aacbb979832
- Report: ~/dev/utils/docket/builds/docket-1ph.14/report-r3.md
- Test-session model: google-ai-ultra/gemini-4-neon

## Goal
Build docket-1ph.14 as the owner picked ("Epics first", docket-q-d350ca2acf769d9d): the Backlog tab gives each epic, and a **No epic** group, one heading with its count and **Hide tickets** / **Show tickets** beside it; each ticket row shows whether it is New or Kept. docket-ys4's parked-epic card (merged as #556) becomes that epic's heading, and **Bring back epic** stays the only group action, visible when folded, shown only on an epic that is itself parked. After Bring back epic, an Undo receipt for the restore sits above the remaining groups. Row actions stay on tickets. A ticket whose epic is not itself in Backlog shows under its epic's heading with ticket-level controls only.


## This round
Your report is accepted on substance: the pictures match "Epics first", and the listed differences from the mockup (ys4's note text, no caption or Epic pill, staying on Backlog after Bring back epic, no parent line on rows, the restore Undo receipt) are fine. Two things before publish:

1. Main moved after your base: docket-p9m.26 (project type in the picker) merged as `f179e051`. Publish refuses pictures taken before a main change to code, so merge cached `origin/main` (it must contain "Merge pull request #592"; if not, tell me): `git merge --no-ff -m "chore(docket-1ph.14): merge main into feat/docket-1ph.14-backlog-epics" origin/main`, then retake all six pictures exactly as before (before = a separate build of `f179e051` from a `git worktree add` under `/var/tmp`, removed afterwards; after = your merged head). Update `Captured:` to the full SHAs.
2. `manifest.json`: `extra` must be a flat list of picture paths, not before/after pairs. Make each row's `extra` the two 658 pictures in order, `[<abs before-…-658.png>, <abs after-…-658.png>]`. In the report, say the 658 pair under each change is before then after.
3. Run `cargo test -p docket-window --lib` once on the merged head, then the final gate once. Send `[docket-1ph.14 report] PATH`.

## Read first
- `AGENTS.md`; `docket show docket-1ph.14`.
- `builds/docket-1ph.14/report.md` and `builds/docket-1ph.14/evidence/design-pack.md` (the mockup, its fixture and how it was built). The prototype branch is archived as `archive/design/docket-1ph.14-backlog-epics`: port the working logic, leave the throwaway parts. Note the mockup was made before docket-ys4 merged; current main has ys4's real epic card and Bring back epic, so build on main's code.
- The Backlog tab in `crates/docket-window/src/backlog.rs` and docket-ys4's `crates/docket-window/src/epic_park.rs`.


## Tickets
docket-1ph.14

## Skills
- `tdd`: window input tests for grouping (each epic one heading with the right count, New/Kept per row, the No epic group), Hide/Show tickets folding and keeping Bring back epic visible when folded, Bring back epic only on a parked epic, the restore's Undo, and a child whose epic is not in Backlog having ticket controls only. Unparented tickets behave as today.
- If folding or the restore receipt adds state beyond a bool per group, declare it as a table (`docket_fsm::machine!`).
- `ux-critique` on the pictures; `verify-before-claiming`.


## Decisions already made
- Match the picked mockup at 074ec915 (pinned pictures in the question), adjusted only where ys4's merged card differs; name any difference in the report.
- What parking and bring-back do on disk stays docket-ys4's; don't change the cascade.


## Scope and boundaries
In: the Backlog tab's grouping, folding, the epic heading's actions and the restore Undo receipt; tests. Out: the Board, List, Graph and Timeline; ticket-level Move to Backlog and Approve.
Running siblings: docket-p9m.26 (project picker; pictures only). Prefix cargo with `nice -n 19 env CARGO_BUILD_JOBS=3 RUST_TEST_THREADS=3`. `git fetch` can fail from builds; use cached `origin/main`. Build any "before" binary from a `git worktree add` outside this worktree (for example under `/var/tmp`, removed afterwards); never copy main's source into `.pi/`.


## Browser checks
None.


## Design
docket-1ph.14 docket-q-d350ca2acf769d9d 0a079ea21ae69ad8736a205ef965234e4a920ee7e45691b3e0d88d4090aec80a Epics first

## Done when
- The tests above pass.
- Pictures for each picked change (expanded, folded, brought-back), each at 1198 dark and 658 light, with the made-up fixture from the design pack: before = cached `origin/main`, after = your head, private headless Sway, tight crops. Use distinct file names `before-<change>-<width>.png` / `after-<change>-<width>.png` in `builds/docket-1ph.14/evidence/`, write `manifest.json` as a list of `{"change":"docket-1ph.14/<change>","before":abs,"after":abs}` (one row per picked change, the other width as `extra`), and put `Captured: <base> <head>` (full SHAs) in the report. Retake them if you commit after capturing.
- Final gate, run once from the main checkout's root: `cd ~/dev/utils/docket && timeout 3600 python3 ~/.agents/skills/dispatch/scripts/closeout.py gate docket-1ph.14 --gate-timeout 3300 --gate 'nice -n 19 env CARGO_BUILD_JOBS=3 RUST_TEST_THREADS=3 scripts/gate.sh'`.
- Report in the `pr` format with `## Review notes`; no owner names. Send `[docket-1ph.14 report] PATH` to t5cg. Don't push.
- After the final commit, record the listed gates for the paths you touched: `(cd ~/dev/utils/docket && python3 ~/dev/utils/skills/skills/dispatch/scripts/closeout.py gate docket-1ph.14 --gate '<command>')`. Repeat `--gate` in order, one per command, no secrets. It runs in ~/dev/utils/docket-worktrees/docket-1ph.14-backlog-epics. Report the exact command list and passing HEAD. If a gate fails, fix it and repeat at the new HEAD.
