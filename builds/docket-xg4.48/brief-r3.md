# Brief: docket-xg4.48

## This build
- Ticket: docket-xg4.48
- Coordinator: Herdr terminal t5cg
- Worktree: ~/dev/utils/docket-worktrees/docket-xg4.48-backlog-muted on fix/docket-xg4.48-backlog-muted
- Main checkout (ticket repo): ~/dev/utils/docket
- Build name (launch owner): docket-xg4.48-backlog-muted
- Base: 178db9e8f56b7ed44f3cf5523db252f2f4bf4dd9
- Report: ~/dev/utils/docket/builds/docket-xg4.48/report-r3.md
- Test-session model: openai-codex/gpt-6.2-sol

## Goal
Build the owner's pick for docket-xg4.48, "Muted Backlog (mockup)". On the Graph, a deferred ticket with no open blocker reads Backlog, with a muted card, the stack icon and the "Backlog" label. Red Blocked stays only for real blockers, closed parents and holds. Ticket: docket-xg4.48 (`docket show docket-xg4.48`).


## This round
Recapture only. Your accepted build is reviewed. Publish refuses its pictures because main has moved, and main's code changes can change what the window looks like. The final comparison must be taken at current main and at your merged head. Don't change code.

1. Merge main: `git -C ~/dev/utils/docket-worktrees/docket-xg4.48-backlog-muted merge --no-ff -m "chore(docket-xg4.48): merge main into fix/docket-xg4.48-backlog-muted" origin/main`. Use exactly that title, because publish's review check rejects any other. If the only conflict is your own `tickets/docket-xg4.48.md` and your side differs from main's only in its `stage:` line, take main's side (`git checkout --theirs` that file, then `git add` it) and say so in the report. Any other conflict: stop and send t5cg the conflicting paths.
2. Recapture every change key in `~/dev/utils/docket/builds/docket-xg4.48/evidence/manifest.json`, with the same made-up data, sizes and themes as your accepted pictures and the same capture script. One change from last round: the owner wants tight crops. Crop each Before and After to the Graph pane only: the count chips row, the cards and the legend, with a small even margin. Leave out the top bar, the Review desk, the tabs and the footer. Use the same crop box for a Before and its After. Take Before at `origin/main` (the commit you just merged) and After at your new HEAD. Use private headless Sway only, never the owner's window.
3. Compare each new After with the same crop of your previously accepted After using `magick compare -metric AE`. Under its own heading, explain every differing pixel and say whether main's changes caused it. If an After differs in a way the owner's pick didn't show, stop and report before going further.
4. Overwrite the manifest and the PNGs in `~/dev/utils/docket/builds/docket-xg4.48/evidence/` (same file names).
5. Write the round report with one line `Captured: <origin/main full sha> <new HEAD full sha>` and the AE table. Send `[docket-xg4.48 report] PATH` to t5cg. Don't run the gate (publish runs it), and don't push.

Prefix any cargo with `nice -n 19 env CARGO_BUILD_JOBS=3 RUST_TEST_THREADS=3`.

## Read first
- `builds/docket-xg4.48/report.md` in the main checkout: the design round's findings, including every reader of the graph `State` that must learn Backlog. Its prototype is on branch `archive/design/docket-xg4.48-backlog-muted`; use it as a guide only and don't merge it.
- The picked design: `docket question show docket-q-4dbfc42101517861 --json`. A copy is at `builds/docket-xg4.48/picked-question.json` if your rules forbid `docket question`.
- `crates/docket-core/src/graph.rs` `eligibility_with_parent`; `crates/docket-window/src/theme.rs` (Muted is Backlog).
- `docs/coordinator.md` is the coordinator's; don't edit it.


## Tickets
docket-xg4.48

## Skills
- `tdd` at `eligibility_with_parent`, and at the window input-test seam for the card. Write each test red first:
  - A backlogged ticket with no blocker reads Backlog.
  - A backlogged ticket with an open blocker stays Blocked.
  - A ready ticket stays Ready, and a closed parent still blocks as today.
- Cover each other State reader the report names (counts, legend, list filters, epic progress badge, lane counts) with a test, or say in the report why one doesn't change.
- `verify-before-claiming`.


## Decisions already made
- The look is exactly as pictured: muted card, stack icon, "Backlog" label. A blocker wins over Backlog.
- Add Backlog to the Graph legend with the same mark.


## Scope and boundaries
In: `crates/docket-core/src/graph.rs` and the window's graph, breadcrumb, legend, list and epic-progress code the report names, with their tests.
Out: how backlogging works; the Board's own lanes beyond the counts the report names.
Running siblings: docket-c9s.9 (Graph keyboard focus, `graph*` and `board*`, real build). Expect overlap in `crates/docket-window/src/graph*`; keep your change narrow and say in the report which files overlap. Prefix cargo with `nice -n 19 env CARGO_BUILD_JOBS=3 RUST_TEST_THREADS=3`.


## Browser checks
None.


## Design
docket-xg4.48 docket-q-4dbfc42101517861 70be029cc7643083fa7af710713f7a5669e914ceead8f8fe808e6d0aa28050ac Muted Backlog (mockup)

## Done when
- The tests above fail before and pass after.
- Recapture the four pictured changes with the same names, with before = main and after = your head, at 1198 dark and 658 light. Use a private headless Sway, made-up data, and launcher.json seeded only in the fixture home. Write `builds/docket-xg4.48/evidence/manifest.json` with absolute paths, and give `Captured: <main> <head>`.
- Final gate, run once from the main checkout's root: `cd ~/dev/utils/docket && timeout 3600 python3 ~/.agents/skills/dispatch/scripts/closeout.py gate docket-xg4.48 --gate-timeout 3300 --gate 'nice -n 19 env CARGO_BUILD_JOBS=3 RUST_TEST_THREADS=3 scripts/gate.sh'`.
- Report with the red and green test names, the pictures, and `## Review notes`. Send `[docket-xg4.48 report] PATH` to t5cg. Don't push.
- After the final commit, record the listed gates for the paths you touched: `(cd "~/dev/utils/docket" && python3 ~/dev/utils/skills/skills/dispatch/scripts/closeout.py gate docket-xg4.48 --gate '<command>')`. Repeat `--gate` in order, one per command, no secrets. It runs in ~/dev/utils/docket-worktrees/docket-xg4.48-backlog-muted. Report the exact command list and passing HEAD. If a gate fails, fix it and repeat at the new HEAD.
