# Brief: docket-1ph.9

## This build
- Ticket: docket-1ph.9
- Coordinator: Herdr terminal t5cg
- Worktree: ~/dev/utils/docket-1ph.9-desk-expand on feat/docket-1ph.9-desk-expand
- Main checkout (ticket repo): ~/dev/utils/docket
- Build name (launch owner): docket-1ph.9-desk-expand
- Base: 9b282791b7023b552c8f97e1cf6f16126d608207
- Report: ~/dev/utils/docket/builds/docket-1ph.9/report-r2.md
- Test-session model: openai-codex/gpt-6.2-sol

## Goal
The Review desk works at the width the owner really uses it, as he picked in "Expand in place" (docket-q-03f70380469eeb4e): a plain "Review desk" heading with a compact Queues menu and History, no tab bar; the queue stays one list, and the chosen item opens inside the list under a Collapse row, with the next item of its group visible below when there is room. The waiting research result is a row at the top that expands and collapses the same way. The owner's rule: never two tab bars stacked, and no tab bar with one tab.


## Read first
- `AGENTS.md`; `docket show docket-1ph.9` in `~/dev/utils/docket`: the notes are the owner's words.
- `docket question show docket-q-03f70380469eeb4e --json`: the approved sheet for option "Expand in place" (change `review-desk`; eight states: Queue, Question, Pull request, Results at the 407 px sidebar in dark and the 658 window in light). The full-window pictures of each state, including 1440 and 1758, are on pr-assets at 0808941c under `docket-1ph.9/<width>-<theme>-<state>/expand-in-place.png` (cached ref `origin/pr-assets`).
- The design round: `builds/docket-1ph.9/report.md` in the main checkout (measured widths, the rendered critique) and the prototype on local branch `archive/design/docket-1ph.9-desk-sidebar` (79a26268). Port what works: its queue/item switch already uses a `docket_fsm` table. Don't merge it.
- The merged desk: `crates/docket-window/src/view/needs_you/` (start at `chrome.rs`, `review_desk_header`).


## Tickets
docket-1ph.9

## Skills
- `tdd` at the desk's input tests (`input_tests::needs_you`): open and collapse by mouse and keyboard, one item open at a time, the next-item row, Results expand/collapse, the Queues menu with per-queue counts, History; no tab bar rendered by the desk at any width; focus returns to the row on Collapse; a draft answer survives collapse and reopen.
- The open/collapsed item state is a state machine: declare it as a `docket_fsm` table (the house rule for nontrivial state).
- `ux-critique` on your final captures; `verify-before-claiming`.


## Decisions already made
- The layout is the pick. From the design round's critique of this option, do these: suppress the next-item preview when it would squeeze the reader; give the Results row the stronger existing control stroke so it reads as clickable; the heading separates open and unread counts and the menu gives per-queue counts, as pictured.
- Keep every action the merged desk has (answer, ask for more evidence, not now, chat, Approve, Send back, results accept and comments). Nothing about what Approve or an answer does changes.
- The design round did not verify keyboard traversal, resize with a draft open, or save/refusal paths: this build does, with tests.
- Anything that would look or behave differently from the approved sheet: stop and ask me with hc send.
- Evidence: native captures in private headless Sway with the design round's made-up fixture, before at your base (the merged desk) and after at your final head, for the eight states of `review-desk`, at the same sizes and themes. The question has one change key, `review-desk`: make a 4x2 sheet for before and for after exactly like the approved one (the prototype's `.pi/sidebar_pack.py` builds it), and add the eight single pictures as extras. Write `~/dev/utils/docket/builds/docket-1ph.9/evidence/manifest.json` with one row (`change`, `before`, `after`, `extra`), new file names. Never the owner's window.


## Scope and boundaries
- `crates/docket-window/src/view/needs_you/` and its input tests. No protected files: lint tables, `guard/`, `scripts/`, `clippy.toml`, `deny.toml`, `rustfmt.toml`, `crates/docket-platform/tests/boundary.rs`.
- Stay in this worktree and branch. Never push or open a pull request. Questions to the coordinator with hc send. Builds cannot fetch from GitHub; use cached refs.
- Your branch starts at `main` (9b282791), which does not have the desk yet. First run `git merge chore/docket-e7x.3-work-into-main` (local branch, 9d4e3cab: the old work-branch tip 87e8c8a9 merged with main, ticket conflicts already resolved by the coordinator; never resolve ticket files yourself). A separate build (docket-e7x.3) is bringing that same commit to main; your pull request is published after that lands, and I will tell you when to merge main.
- Two builds are parked behind this one and will be redone on top of it: docket-2tn (counts for waiting research results in the project badge and Decisions count) and docket-xg4.35 (pull request card spacing). Don't do their work; keep the Results row and the pull request card in the reader structurally as they are so they can follow.
- Running siblings: footer (docket-xg4.29), pull request cards (docket-sux), Change list rows (docket-xg4.46), Stalled design round (docket-xg4.44), macOS menus, Herdr reads, document reader. None edits the desk.


## Browser checks
None.


## Design
docket-1ph.9 docket-q-03f70380469eeb4e bf63aa1d8119d73fe45960a10272959d37acb40cdd5e74bcc8993e92a944f6d6 Queue and item tabs


## Done when
- The input tests above pass and the eight captures match the approved sheet; differences are listed under their own heading.
- Final gate, after merging main when I say it moved, from the main checkout's root (the command reads your branch and doesn't touch the main checkout's files; gate.sh takes a machine-wide slot itself): `cd ~/dev/utils/docket && timeout 3600 python3 ~/.agents/skills/dispatch/scripts/closeout.py gate docket-1ph.9 --gate 'nice -n 19 env CARGO_BUILD_JOBS=3 RUST_TEST_THREADS=3 scripts/gate.sh'`. Wrap long test runs in `timeout 600`. If it fails only on the pull-observation lock flake (docket-p9m.19.8), rerun once.
- Report sent as `[docket-1ph.9 report] PATH`, with a `Visual change:` line for `review-desk` and a `## Review notes` section.
- After the final commit, record the listed gates for the paths you touched: `(cd "~/dev/utils/docket" && python3 ~/dev/utils/skills/skills/dispatch/scripts/closeout.py gate docket-1ph.9 --gate '<command>')`. Repeat `--gate` in order, one per command, no secrets. It runs in ~/dev/utils/docket-1ph.9-desk-expand. Report the exact command list and passing HEAD. If a gate fails, fix it and repeat at the new HEAD.
