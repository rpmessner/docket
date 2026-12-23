# Brief: docket-ys4

## This build
- Ticket: docket-ys4
- Coordinator: Herdr terminal t5cg
- Worktree: ~/dev/utils/docket-ys4-park-epic on feat/docket-ys4-park-epic
- Main checkout (ticket repo): ~/dev/utils/docket
- Build name (launch owner): docket-ys4-park-epic
- Base: 55b1b39a69c76835d2183edd9acc6d1a406de80d
- Report: ~/dev/utils/docket/builds/docket-ys4/report-r4.md
- Test-session model: openai-codex/gpt-6.2-sol

## Goal
The owner parks a whole epic from the Board and brings it back from the Backlog tab, without a ticket number or a terminal. He picked "Board row" (docket-q-d68ba376fed429a3) and calls this urgent: a "Move to Backlog" button on the epic's own row of the Board, a confirmation in place under the row with the counts, a line with Undo right after, and the epic as one card in the Backlog tab with "Bring back epic".


## This round
Recapture only. Your accepted build is reviewed. Publish refuses its pictures because main has moved, and main's code changes can change what the window looks like. The final comparison must be taken at current main and at your merged head. Don't change code.

1. Merge main: `git -C ~/dev/utils/docket-ys4-park-epic merge --no-ff -m "chore(docket-ys4): merge main into feat/docket-ys4-park-epic" origin/main`. Use exactly that title, because publish's review check rejects any other. If the merge conflicts, stop and send t5cg the conflicting paths.
2. Recapture every change key in `~/dev/utils/docket/builds/docket-ys4/evidence/manifest.json`, with the same made-up data, sizes, themes and crops as your accepted pictures and the same capture script. Take Before at `origin/main` (the commit you just merged) and After at your new HEAD. Use private headless Sway only, never the owner's window.
3. Compare each new After with your previously accepted After using `magick compare -metric AE`. Under its own heading, explain every differing pixel and say whether main's changes caused it. If an After differs in a way the owner's pick didn't show, stop and report before going further.
4. Overwrite the manifest and the PNGs in `~/dev/utils/docket/builds/docket-ys4/evidence/` (same file names).
5. Write the round report with one line `Captured: <origin/main full sha> <new HEAD full sha>` and the AE table. Send `[docket-ys4 report] PATH` to t5cg. Don't run the gate (publish runs it), and don't push.

Prefix any cargo with `nice -n 19 env CARGO_BUILD_JOBS=3 RUST_TEST_THREADS=3`.

## Read first
- `AGENTS.md`; `docket show docket-ys4` in `~/dev/utils/docket`.
- `docket question show docket-q-d68ba376fed429a3 --json`: the approved pictures, change keys `action`, `confirmation`, `undo`, `bring-back`, option "Board row".
- The design round's report and design pack in the main checkout: `builds/docket-ys4/report.md` (section "What existing parking and restore do") and `builds/docket-ys4/evidence/design-pack.md` (the state machine it model-checked). Its prototype is the local branch `archive/design/docket-ys4-park-epic`: port what works (`park_epic_mock.rs` declares the machine), don't merge it; it switched between scratch snapshots and wrote nothing real.
- The existing park cascade (`docket triage` park and bring-back, their code and tests) and the ticket-level Move to Backlog with its Undo receipt in the window.


## Tickets
docket-ys4

## Skills
- `principles` → state-machine-skeleton: the flow (idle, confirming, parked with a live Undo, restored, refused as stale) is a declared table with a pure step; use the repo's `docket-fsm`.
- `tdd`: core or CLI tests for the group record and restore first, then window input tests that click the real button, confirm, Undo, and bring back.
- `ui-patterns` for the refusal and stale-Undo wording; `verify-before-claiming`.


## Decisions already made
- Parking uses the existing cascade unchanged: the epic and every ticket under it that inherits its approval go to Backlog; tickets the owner approved separately stay approved; running builds are not stopped. The confirmation states those three counts in the pictured words.
- New in core: the move records exactly which tickets it parked, so Undo and "Bring back epic" restore that group and only that group. Restore rechecks each ticket's current state: it never reopens work that was parked or closed separately, and never overwrites a decision made in between; what it skips, it says. An Undo whose record is stale refuses and changes nothing.
- Plain bring-back of one ticket behaves as today.
- Keyboard: the button and the confirmation are reachable and operable from the keyboard; Escape cancels the confirmation.
- The owner needs this soon. Build it in this order and commit each slice so that the first two can be published alone if I ask: (1) group record and restore in core with tests; (2) the Board row action, confirmation and Undo; (3) the epic card in the Backlog tab with Bring back epic. Tell me with `[docket-ys4 progress]` when slices 1 and 2 are committed and their tests pass.
- Where the pictures cannot be met on the current window, stop before the final captures and send proposal pictures as `[docket-ys4 images] <folder>` with one line per difference; the owner decides from pictures.
- Evidence: native captures in private headless Sway, made-up data (the design round's fixture: one epic with eight tickets, two building, one separately approved, and a second epic left alone), Before at your base and After at your final head, for the four change keys, each as the pictured pair (1198 dark above 658 light) or as separate files per width if pairing is awkward; say which. Crop tightly, no right-hand panel in frame. Write `~/dev/utils/docket/builds/docket-ys4/evidence/manifest.json`: one row per change key (`change` as `docket-ys4/<key>`, `before`, `after`), plain distinct file names in that folder.


## Scope and boundaries
- The park record and group restore in `crates/docket-core` and the CLI that exposes them; the Board's epic rows and the Backlog tab in `crates/docket-window`; their tests. The epic's own lane board, List, Graph and Timeline are not in this slice: note any gap you see there in the report, change nothing.
- No protected files: lint tables, `guard/`, `scripts/`, `clippy.toml`, `deny.toml`, `rustfmt.toml`, `crates/docket-platform/tests/boundary.rs`.
- Stay in this worktree and branch. Never push or open a pull request. Questions to the coordinator with hc send.
- Your base is `main` (55b1b39a), which has today's Board changes: the Stalled lane rule and the "Coordinator handoff" shelf (#502). The machine is heavily loaded: prefix cargo with `nice -n 19 env CARGO_BUILD_JOBS=3 RUST_TEST_THREADS=3`, wrap long test runs in `timeout 600`.
- Running siblings: docket-xg4.46 and docket-xg4.35 (pull requests tab), docket-nwi.30 (slot ranks), docket-e7x.4 (`scripts/` only), docket-2tn (badge counts). None touch the Board's epic rows or the Backlog tab.


## Browser checks
None.


## Design
docket-ys4 docket-q-d68ba376fed429a3 bc1ce3d15c43c48792c418b01e7f3d5e60669e3f815976445a184840733d6a53 Board row

## Done when
- Tests pass for: parking an epic from the Board parks the inheriting tickets and leaves the separately approved one; the confirmation's three counts match the fixture; Undo restores exactly the parked group; a stale Undo refuses and changes nothing; Bring back epic from the Backlog tab restores the group and skips, by name, anything changed in between; one-ticket bring-back is unchanged.
- The four captures match the approved pictures; differences are listed under their own heading.
- Final gate from the main checkout's root (it reads your branch and takes a machine-wide gate slot; a timeout spent entirely queued is not a failure: rerun): `cd ~/dev/utils/docket && timeout 3600 python3 ~/.agents/skills/dispatch/scripts/closeout.py gate docket-ys4 --gate-timeout 3300 --gate 'nice -n 19 env CARGO_BUILD_JOBS=3 RUST_TEST_THREADS=3 scripts/gate.sh'`. If it fails only on the pull-observation lock flake (docket-p9m.19.8), rerun once.
- Report sent as `[docket-ys4 report] PATH`, with a `Captured: <base full sha> <head full sha>` line, a `Visual change:` line per change key and a `## Review notes` section.
- After the final commit, record the listed gates for the paths you touched: `(cd "~/dev/utils/docket" && python3 ~/dev/utils/skills/skills/dispatch/scripts/closeout.py gate docket-ys4 --gate '<command>')`. Repeat `--gate` in order, one per command, no secrets. It runs in ~/dev/utils/docket-ys4-park-epic. Report the exact command list and passing HEAD. If a gate fails, fix it and repeat at the new HEAD.
