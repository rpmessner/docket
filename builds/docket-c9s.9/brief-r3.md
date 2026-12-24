# Brief: docket-c9s.9

## This build
- Ticket: docket-c9s.9
- Coordinator: Herdr terminal t5cg
- Worktree: ~/dev/utils/docket-worktrees/docket-c9s.9-tab-shortcut on fix/docket-c9s.9-tab-shortcut
- Main checkout (ticket repo): ~/dev/utils/docket
- Build name (launch owner): docket-c9s.9-tab-shortcut
- Base: 7a422b75ccd0770afece2a6110f3cbfde73ea1b8
- Report: ~/dev/utils/docket/builds/docket-c9s.9/report-r3.md
- Test-session model: openai-codex/gpt-6.2-sol

## Goal
Build the owner's pick for docket-c9s.9, "Fix tooltip and Graph order":
- On the Board and the Graph, the keyboard reaches a card's local Open build shortcut in a sensible order.
- Its focus tooltip reads "Open build in Herdr" on one line.
- One Enter opens the build exactly once.

Ticket: docket-c9s.9 (`docket show docket-c9s.9`, including its 2026-12-23 note).


## This round
Recapture only. Your accepted build is reviewed. Publish refuses its pictures because main has moved, and main's code changes can change what the window looks like. The final comparison must be taken at current main and at your merged head. Don't change code.

1. Merge main: `git -C ~/dev/utils/docket-worktrees/docket-c9s.9-tab-shortcut merge --no-ff -m "chore(docket-c9s.9): merge main into fix/docket-c9s.9-tab-shortcut" origin/main`. Use exactly that title, because publish's review check rejects any other. If the only conflict is your own `tickets/docket-c9s.9.md` and your side differs from main's only in its `stage:` line, take main's side (`git checkout --theirs` that file, then `git add` it) and say so in the report. Any other conflict: stop and send t5cg the conflicting paths.
2. Recapture every change key in `~/dev/utils/docket/builds/docket-c9s.9/evidence/manifest.json`, with the same made-up data, sizes, themes and crops as your accepted pictures and the same capture script. Take Before at `origin/main` (the commit you just merged) and After at your new HEAD. Use private headless Sway only, never the owner's window.
3. Compare each new After with your previously accepted After using `magick compare -metric AE`. Under its own heading, explain every differing pixel and say whether main's changes caused it. If an After differs in a way the owner's pick didn't show, stop and report before going further.
4. Overwrite the manifest and the PNGs in `~/dev/utils/docket/builds/docket-c9s.9/evidence/` (same file names).
5. Write the round report with one line `Captured: <origin/main full sha> <new HEAD full sha>` and the AE table. Send `[docket-c9s.9 report] PATH` to t5cg. Don't run the gate (publish runs it), and don't push.

Prefix any cargo with `nice -n 19 env CARGO_BUILD_JOBS=3 RUST_TEST_THREADS=3`.

## Read first
- `docket question show docket-q-e48730cd3606a919 --json` is the picked design. Read it into a file in your worktree only if your rules forbid `docket question`; the coordinator has saved a copy at `~/dev/utils/docket/builds/docket-c9s.9/picked-question.json`.
- `builds/docket-c9s.9/report.md`: the design round's tab order, the cause of the Graph miss (`graph/batch.rs::prepare_batch` and `graph.rs::Camera::shortcut_fits`), and its prototype. The prototype commit 5367a634 is on branch `archive/design/docket-c9s.9-tab-shortcut`. Use it as a guide only; don't merge it.
- The kit's tab handling (`kit::tab_key`) and the card shortcut from docket-c9s.4 on main.
- `docs/coordinator.md` is the coordinator's; don't edit it.


## Tickets
docket-c9s.9

## Skills
- `tdd` at the window's input-test seam (`crates/docket-window/src/input_tests`). Write each test red first:
  - Board: card → Tab → shortcut → Tab → next card, and Shift+Tab back.
  - Graph: from the batch approval button, Tab goes through the toolbar to the shortcut, with the batch preview cleared before focus reaches it.
  - The keyboard tooltip fits on one line (bounds height of one line) on both panes.
  - Exactly one `agent.focus` call per Enter on the focused shortcut, on both panes. Today it makes two.
- `verify-before-claiming`, and native capture for the after pictures.


## Decisions already made
- Keep the ring and the order exactly as pictured.
- Graph cards gain no stop. "Runs on <machine>" stays plain text.
- Hover tooltips and Work approvals stay unchanged.
- Remove the duplicate activation path rather than de-duplicating calls downstream.


## Scope and boundaries
In: `crates/docket-window/src/board*`, `crates/docket-window/src/graph*`, the card shortcut and kit tab or tooltip code they need, and their input tests.
Out: other panes' tab order, global key bindings, what the shortcut does.
Running siblings: docket-p9m.25 (pull card tests, `pulls/`), docket-nwi.15 (slots), fix rounds for c9s.3 and ys4. Prefix cargo with `nice -n 19 env CARGO_BUILD_JOBS=3 RUST_TEST_THREADS=3`.
Main 7a422b75 fails two pull-card tests until docket-p9m.25 lands. If they're the only gate failures, report with the gate log and don't touch them.


## Browser checks
None.


## Design
docket-c9s.9 docket-q-e48730cd3606a919 042db27659549863d4266e11fc9188b17eb48212883d4d5c14934d4d6d114b13 Fix tooltip and Graph order

## Done when
- The tests above fail before and pass after.
- Recapture the six pictured changes with the same names, at 1198 dark and 658 light, in a private headless Sway with made-up data. Use before = main and after = your head. Write `builds/docket-c9s.9/evidence/manifest.json` for them, with absolute paths, and give `Captured: <main> <head>` in the report.
- Final gate, run once from the main checkout's root: `cd ~/dev/utils/docket && timeout 3600 python3 ~/.agents/skills/dispatch/scripts/closeout.py gate docket-c9s.9 --gate-timeout 3300 --gate 'nice -n 19 env CARGO_BUILD_JOBS=3 RUST_TEST_THREADS=3 scripts/gate.sh'`.
- Report with red and green test names, the pictures, and `## Review notes`. Send `[docket-c9s.9 report] PATH` to t5cg. Don't push.
- After the final commit, record the listed gates for the paths you touched: `(cd "~/dev/utils/docket" && python3 ~/dev/utils/skills/skills/dispatch/scripts/closeout.py gate docket-c9s.9 --gate '<command>')`. Repeat `--gate` in order, one per command, no secrets. It runs in ~/dev/utils/docket-worktrees/docket-c9s.9-tab-shortcut. Report the exact command list and passing HEAD. If a gate fails, fix it and repeat at the new HEAD.
