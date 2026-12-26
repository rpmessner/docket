# Brief: docket-xg4.37.2

## This build
- Ticket: docket-xg4.37.2
- Coordinator: Herdr terminal t5cg
- Worktree: ~/dev/utils/docket-xg4.37.2 on feat/docket-xg4.37.2-stalled-chip
- Main checkout (ticket repo): ~/dev/utils/docket
- Build name (launch owner): stallchip
- Base: 40833877aa09603d4933ec455ff2bb578aa23583
- Report: ~/dev/utils/docket/builds/docket-xg4.37.2/report-r2.md
- Test-session model: openai-codex/gpt-6.2-sol

## Goal
Build docket-xg4.37.2 as the owner picked (Count Stalled tickets): the footer chip counts tickets whose build stalled, with the label the picture shows. Match the picked picture at 1198 dark and 658 light.


## This round
The coordinator is t5cg. Your pull request #479 (the footer chip counts Stalled tickets) was held while the owner redefined Stalled. That is merged: pull request 502 (docket-xg4.44) gives the Board, the List and the footer chip one Stalled rule and adds a "Coordinator handoff" shelf, and pull request 496 made the chip a button that opens the Stalled filter. `main` is 55b1b39a69c76835d2183edd9acc6d1a406de80d (cached `origin/main` is current) and #479 now targets `main` and conflicts. This round decides what, if anything, of your branch is still needed.

1. Read `docs/specs/status-vocabulary.md` on `main` and the merged chip code, then diff your branch against `main` (`git diff origin/main...HEAD --stat`: 12 files, among them `crates/docket-window/src/view.rs`, `machines/work.rs`, `input_tests/unreadable_records.rs`, `input_tests/visual_system/status_followup.rs`, `input_tests/ledger/stalled.rs`, `input_tests/wake.rs`).
2. Sort every change on your branch into: (a) superseded by #502 or #496: main already does it, or does it differently by the owner's later pick; (b) still wanted and not on main, saying exactly what the owner would see or what a test protects; (c) contradicts the merged rule.
3. If (b) is empty: change nothing, don't merge, and report that the branch is fully superseded, with the evidence per file. I then close #479.
4. If (b) is not empty: tell me what it is with `[docket-xg4.37.2 question]` before doing any work. Don't merge `main` or resolve conflicts until I answer; anything that changes how the window looks needs the owner's pick from pictures.
5. Report to the path in this brief: the three lists with file and line references, and `## Review notes`. Send `[docket-xg4.37.2 report] PATH` to t5cg. No gate is needed if nothing changed. Don't push.

Running siblings: docket-xg4.35 and docket-xg4.46 (pull requests tab), docket-ys4 (Board epic rows and Backlog tab), docket-nwi.30 (slot ranks), docket-nwi.35 and docket-e7x.4 (`scripts/`).

## Read first
- `AGENTS.md`; `docket show docket-xg4.37.2` in `~/dev/utils/docket`.
- The picked option's pictures in docket-q-cea58b282b44cec4 (`docket question show docket-q-cea58b282b44cec4 --json`) and the design round's records in `builds/docket-xg4.37/` and `~/dev/utils/docket-assets/docket-xg4.37.2/`.
- The footer chip and how a stalled build is detected today; docket-xg4.37's merged status words (#463).


## Tickets
docket-xg4.37.2

## Skills
- `tdd` at the footer's rendered input tests.
- `ux-critique` on your captures against the picked picture.
- `code-review`, `verify-before-claiming`.


## Decisions already made
- Build exactly the picked change, local-footer. The count uses the same Stalled rule the Board already shows, not a second definition; if the picture and the code disagree about what counts, ask me.
- Leave the other status words (xg4.37) and xg4.24's marks alone.
- Native before/after captures with made-up data in private headless Sway at the current tip and your head, in builds/docket-xg4.37.2/evidence/local-footer/{before,after}.png at 1198 dark and 658 light with a manifest.json; put 'Captured: BASE HEAD' in report.md. Don't reuse the question's file names. docket-xg4.37.1 (t-slotlane) is building the Board's Slot wait lane at the same time; stay out of the Board lanes.
- The cached origin ref is current at launch; builds can't fetch. Gate: scripts/gate.sh through closeout gate with --gate-timeout 5400 and outer timeout 6000. Write report.md and send me its path.


## Scope and boundaries
- Stay in this worktree and branch. Never push or open a pull request. Questions to the coordinator with hc send.
- The integration branch is `feat/docket-dnc.37.3-split-desk` (docket.toml work_branch), never main. When told the tip moved: `git fetch origin feat/docket-dnc.37.3-split-desk && git merge FETCH_HEAD`.


## Browser checks
None.


## Design
docket-xg4.37.2 docket-q-cea58b282b44cec4 3d2310c984db44a32e3c630fc25633e07b7899607a2735ec5dea19b15918d44d Count Stalled tickets

## Done when
- Final gate, after merging the integration tip, from the main checkout's root (the command reads your branch and doesn't touch the main checkout's files; gate.sh takes a machine-wide slot itself): `cd ~/dev/utils/docket && timeout 3600 python3 ~/.agents/skills/dispatch/scripts/closeout.py gate docket-xg4.37.2 --gate 'nice -n 19 env CARGO_BUILD_JOBS=3 RUST_TEST_THREADS=3 scripts/gate.sh'`. Wrap long test runs in `timeout 600`.
- Report sent as `[docket-xg4.37.2 report] PATH`.
- After the final commit, record the listed gates for the paths you touched: `(cd "~/dev/utils/docket" && python3 ~/dev/utils/skills/skills/dispatch/scripts/closeout.py gate docket-xg4.37.2 --gate '<command>')`. Repeat `--gate` in order, one per command, no secrets. It runs in ~/dev/utils/docket-xg4.37.2. Report the exact command list and passing HEAD. If a gate fails, fix it and repeat at the new HEAD.
