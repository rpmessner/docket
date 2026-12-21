# Brief: docket-xg4.44

## This build
- Ticket: docket-xg4.44
- Coordinator: Herdr terminal t5cg
- Worktree: ~/dev/utils/docket-xg4.44-stalled-rule on feat/docket-xg4.44-stalled-rule
- Main checkout (ticket repo): ~/dev/utils/docket
- Build name (launch owner): docket-xg4.44-stalled-rule
- Base: 9b282791b7023b552c8f97e1cf6f16126d608207
- Report: ~/dev/utils/docket/builds/docket-xg4.44/report-r2.md
- Test-session model: openai-codex/gpt-6.2-sol

## Goal
Stalled means one thing everywhere, as the owner picked in "Coordinator handoff shelf" (docket-q-85f4b9d161b0237b): a session that fell out of the normal process and needs someone to look (attention in Herdr, a claim with no build running, a usage limit reached, a gate not responding). The Board's Stalled lane, the List's Stalled filter and the footer chip always show the same tickets. A build that ended its turn and waits for the coordinator to review or publish it no longer counts: it shows on a "Coordinator handoff (N)" shelf under the Board's lanes, each card saying "Waiting for review" or "Waiting to publish". A ticket with an unreadable hold or question shows as Blocked with its warning on both Board and List.


## Read first
- `AGENTS.md`; `docket show docket-xg4.44`, `docket show docket-xg4.37.2` (the owner's words are in its notes) and `docket show docket-xg4.41` in `~/dev/utils/docket`.
- `docket question show docket-q-85f4b9d161b0237b --json`: the approved pictures, change keys `board-1198-dark`, `list-1198-dark`, `board-658-light`, `list-658-light`, option "Coordinator handoff shelf". Pictures on cached `origin/pr-assets` at 7abea7cf under `docket-xg4.44/<change>/handoff-shelf.png`.
- The design round: `builds/docket-xg4.44/report.md` and `builds/docket-xg4.44/evidence/design-pack.md` in the main checkout, and the prototype on local branch `archive/design/docket-xg4.44-stalled-meaning` (`crates/docket-window/src/board/stalled_prototype.rs`). Port the rule; don't merge the branch.
- The status vocabulary spec in `docs/specs/` (docket-xg4.24) that defined Stalled: update it so the spec and the code say the same thing.


## Tickets
docket-xg4.44

## Skills
- The display-state rule is one pure function that every view uses; test it there first with the design round's fixture (thirteen claimed tickets: four escaped, six waiting for review or publish, two building, one unreadable hold): Stalled is exactly the four. Then window input tests: the Board lane, the List filtered to Stalled and the footer chip show the same four ids; the shelf lists the six with the right label each; an unreadable hold and an unreadable question both show Blocked with the warning on Board and List (the question case was not pictured; test it).
- `tdd`, `verify-before-claiming`, `ux-critique` on the final captures.


## Decisions already made
- The pick settles the rule and the shelf. From the design round's critique: check a crowded Board (many cards in the lanes) so the shelf is not pushed out of reach, capture that case as an extra and say what you did about it.
- The chip's count comes from the shared rule. That replaces the counting rule of docket-xg4.37.2 (pull request 479, held, will not merge as it is) and settles the Board/List mismatch of docket-xg4.41; say in the report whether anything of either is left to do after this build.
- The footer build docket-xg4.29 (running, not merged) renames footer labels and makes the chip a button that opens the List filtered to Stalled in the chip's repo. Don't redo that; keep the chip's count behind one function so the two merge cleanly. The chip's ink contrast is left to footer styling.
- Anything that would look or behave differently from the approved pictures: stop and ask me with hc send.
- Evidence: native captures in private headless Sway with the design round's made-up fixture, before at your base and after at your final head, for the four change keys, cropped as the approved pictures are (the main pane with the chip inset; no right-hand panel). Write `~/dev/utils/docket/builds/docket-xg4.44/evidence/manifest.json`, one row per change key (`change`, `before`, `after`, optional `extra`), new file names. Never the owner's window.


## Scope and boundaries
- The shared display-state rule and its users in `crates/docket-window` (Board, List, footer chip), the status spec, and their tests. How builds, stages and holds are recorded does not change. No protected files: lint tables, `guard/`, `scripts/`, `clippy.toml`, `deny.toml`, `rustfmt.toml`, `crates/docket-platform/tests/boundary.rs`.
- Stay in this worktree and branch. Never push or open a pull request. Questions to the coordinator with hc send. Builds cannot fetch from GitHub; use cached and local refs. Never resolve a conflict in a ticket file yourself.
- Your branch starts at `main` (9b282791), which lacks today's other merges. First run `git merge integration/docket-e7x.3-pin` (local branch, 9d4e3cab: the old work-branch tip merged with main, ticket conflicts already resolved). A separate build (docket-e7x.3) is bringing that commit to main; your pull request is published after it lands, and I will tell you when to merge main.
- Running siblings: Review desk (docket-1ph.9, right-hand panel only), footer (docket-xg4.29), pull request cards (docket-sux), Pictures list (docket-xg4.46).


## Browser checks
None.


## Design
docket-xg4.44 docket-q-85f4b9d161b0237b b2097853307cf50cb6be6b58021942452022111caeb872253d4c34566d6e134b Coordinator handoff shelf


## Done when
- The tests above pass and the four captures match the approved pictures; differences are listed under their own heading.
- Final gate, after merging main when I say it moved, from the main checkout's root (the command reads your branch and doesn't touch the main checkout's files; gate.sh takes a machine-wide slot itself): `cd ~/dev/utils/docket && timeout 3600 python3 ~/.agents/skills/dispatch/scripts/closeout.py gate docket-xg4.44 --gate 'nice -n 19 env CARGO_BUILD_JOBS=3 RUST_TEST_THREADS=3 scripts/gate.sh'`. Wrap long test runs in `timeout 600`. If it fails only on the pull-observation lock flake (docket-p9m.19.8), rerun once.
- Report sent as `[docket-xg4.44 report] PATH`, with a `Visual change:` line per change key and a `## Review notes` section.
- After the final commit, record the listed gates for the paths you touched: `(cd "~/dev/utils/docket" && python3 ~/dev/utils/skills/skills/dispatch/scripts/closeout.py gate docket-xg4.44 --gate '<command>')`. Repeat `--gate` in order, one per command, no secrets. It runs in ~/dev/utils/docket-xg4.44-stalled-rule. Report the exact command list and passing HEAD. If a gate fails, fix it and repeat at the new HEAD.
