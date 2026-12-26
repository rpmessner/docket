# Brief: docket-yxv

## This build
- Ticket: docket-yxv
- Coordinator: Herdr terminal t805
- Worktree: ~/dev/utils/docket-worktrees/docket-yxv-graph-lines on feat/docket-yxv-graph-lines
- Main checkout (ticket repo): ~/dev/utils/docket
- Build name (launch owner): docket-yxv-graph-lines
- Base: 72d3ad7662d28d4fcd24d9de359dd894ee4e8f97
- Report: ~/dev/utils/docket/builds/docket-yxv/report-r4.md
- Test-session model: google-ai-ultra/gemini-4-neon

## Goal
In the Graph, every line can be followed on its own from the ticket it leaves to the ticket it enters (the owner's pick, option B). Lines leaving one ticket start at their own heights, lines crossing the same row never sit on top of each other, and every line gets its own way into a ticket and its own arrowhead.


## This round
Captures only; no code change.

Publish needs the comparison captured at the current base and head: base `951833cb86e0ddf191b62247a938570a019fd1c2` (current `origin/main`, which added only a docs note since 72d3ad76) and head `d746f9008a0474e3f632ea6a09ccbd3c8217258f` (your branch).

- Rebuild "before" from `951833cb` (outside the worktree, as you did for 72d3ad76) and recapture all 8 before pictures; recapture the 8 after pictures from `d746f900`. Same window sizes, themes, scratch data and crop boxes as round 3, same basenames, same manifest.
- If you can't reach `951833cb` from your shell (`git fetch` may fail), say so and stop: the coordinator will fetch it for you.
- In `report-r4.md`, add the line `Captured: 951833cb86e0ddf191b62247a938570a019fd1c2 d746f9008a0474e3f632ea6a09ccbd3c8217258f` under Captures.


## Read first
- `AGENTS.md`; `docket show docket-yxv` (its checklist is the acceptance list) in `~/dev/utils/docket`.
- The picked mockup: `https://github.com/rpmessner/docket/blob/3dc7a2aaf985c620b452daeaf28b8e07cf4f98ae/docket-yxv/graph-lines/option-b.png?raw=true` and today: `.../graph-lines/today.png?raw=true` (same pin). It is a mockup; match its idea, not its pixels.
- `crates/docket-core/src/graph/layout.rs` (`tracks`: one vertical lane per target ticket per gap) and `crates/docket-window/src/graph/diagram.rs` (every horizontal run at the row's center). The existing clearance test and graph tests.
- The owner's throwaway drawing script `~/.cache/owner-chat/graph-lines/draw.py`, for its ordering rule only.


## Tickets
docket-yxv

## Skills
- `tdd` in docket-core's layout: no two lines share any stretch; lines leaving one ticket never cross each other on the way out; a ticket with one line out keeps it in the middle; a line between tickets on the same row stays straight; every line has its own way in and arrowhead; the layout is the same every time for the same tickets.
- The clearance test: lines stay clear of every card and stay apart at the zoom levels it covers, or merge on purpose below a readable zoom.
- `verify-before-claiming`; `ux-critique` on the captures.


## Decisions already made
- A second copy for a "before" comparison is built outside the worktree (under `/var/tmp/<build name>/` or the build's scratch folder), never under its `.pi/`.
- Option B, as picked. Leave alone: ticket positions, line colors, dashes for closed blockers, highlighting, the moving dot, zoom, pan and Fit.
- Very busy tickets may get smaller gaps and smaller arrowheads; graphs may get slightly wider or narrower.


## Scope and boundaries
In: `crates/docket-core/src/graph/layout.rs`, `crates/docket-window/src/graph/diagram.rs`, their tests.
Out: card layout, colors, the rest of the window.
Running siblings: docket-n0r.2 (settings CLI), docket-s24.1, s24.2, s24.3 (window GitHub reads). No shared files expected.
Capture in a private headless Sway with made-up or docket-only data (docket's own tickets are fine), never the owner's real window. Prefix cargo with `nice -n 19 env CARGO_BUILD_JOBS=3 RUST_TEST_THREADS=3`.


## Browser checks
None.


## Design
docket-yxv docket-q-0b610fb5d632ec0c 3462c00aa35c089a4c1211789d31ae469d4dfd7dc51baa4989cb59f03cc12619 A: lines spread, arrivals join (mockup)

## Done when
- The 16 pictures are recaptured at those revisions in `builds/docket-yxv/evidence/`, and `report-r4.md` has the Captured line. No gate rerun (no code change). Send `[docket-yxv report] PATH`. Don't push.
- After the final commit, record the listed gates for the paths you touched: `(cd ~/dev/utils/docket && python3 ~/dev/utils/skills/skills/dispatch/scripts/closeout.py gate docket-yxv --gate '<command>')`. Repeat `--gate` in order, one per command, no secrets. It runs in ~/dev/utils/docket-worktrees/docket-yxv-graph-lines. Report the exact command list and passing HEAD. If a gate fails, fix it and repeat at the new HEAD.
