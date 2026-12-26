# Brief: docket-t9p

## This build
- Ticket: docket-t9p
- Coordinator: Herdr terminal t805
- Worktree: ~/dev/utils/docket-worktrees/docket-t9p-blocks-label on fix/docket-t9p-blocks-label
- Main checkout (ticket repo): ~/dev/utils/docket
- Build name (launch owner): docket-t9p-blocks-label
- Base: 4ec87cbd106159d0ea6c55792b26993bea784f27
- Report: ~/dev/utils/docket/builds/docket-t9p/report-r2.md
- Test-session model: google-ai-ultra/gemini-4-neon

## Goal
On the Graph, a blocked card's "unblocks N" label is always whole: it moves to the right end of the title line, muted, and the top line holds only the ticket ID and status word (the owner's pick, option B).


## Read first
- `AGENTS.md`; `docket show docket-t9p` in `~/dev/utils/docket`.
- The picked mockups (same pin): `https://github.com/rpmessner/docket/blob/f175c826f97cd412fadbeeb7ec5f6bbead659479/docket-t9p/card-wide/b-card-wide.png?raw=true` and `.../docket-t9p/header-closeup/b-header-closeup.png?raw=true`; today: `.../card-wide/before-card-wide.png?raw=true`, `.../header-closeup/before-header-closeup.png?raw=true`.
- The cause: the label's box on the card header in `crates/docket-window/src/graph/` is `flex_1 min_w_0 overflow_hidden justify_end`, so the start of the label is clipped behind the ID. The prototype that made the mockups is on local branch `archive/design/docket-t9p-blocks-label` (commit a1491c6e): read it, don't merge it.
- `builds/docket-t9p/report.md` in the main checkout (design round findings).


## Tickets
docket-t9p

## Skills
- `tdd` with the window's graph tests: a blocked card with a long ID shows "unblocks N" whole on the title line and the ID whole on the top line; the title shortens with "…" instead; the label keeps today's hide rules (in review, Closed, Building, under 155 px width).
- Compact cards (no title row, height under 27 px) keep the label in the header as today; test it.
- `verify-before-claiming`; `ux-critique` on the captures.


## Decisions already made
- A second copy for a "before" comparison is built outside the worktree (under `/var/tmp/<build name>/` or the build's scratch folder), never under its `.pi/`.
- Option B. Label muted, right-aligned on the title line. Card size and positions unchanged.
- Leave alone: line routing (docket-yxv, PR 610), card positions, the narrow (under 155 px) rule.


## Scope and boundaries
In: the card drawing under `crates/docket-window/src/graph/` and its tests.
Out: line routing, layout, other screens.
Running siblings: docket-yxv (Graph lines, PR 610, touches graph layout and routing; keep to the card header), docket-n0r.9 (settings design round), docket-cuj and docket-s24.1 (in review).
Capture in a private headless Sway with a scratch copy of docket's tickets, never the owner's real window. Prefix cargo with `nice -n 19 env CARGO_BUILD_JOBS=3 RUST_TEST_THREADS=3`.


## Browser checks
None.


## Design
docket-t9p docket-q-bc1bca40da463329 3c03017755fb5ccf8e77c54d0f5ab0eae496bb5a5b758ec8302dc8b44787fdf7 B: label on the title line (mockup)


## Done when
- The tests above pass.
- Captures before (cached `origin/main` build, outside the worktree) and after, same size, theme and data, on the docket-n0r graph at 1600 wide light, for changes `docket-t9p/card-wide` (the row of cards) and `docket-t9p/header-closeup` (2x close-up of the card tops). Every PNG basename is unique (for example `before-card-wide.png`, `after-card-wide.png`). Write `builds/docket-t9p/evidence/manifest.json` with both changes. Crop tightly.
- Final gates, run once from the main checkout's root: `cd ~/dev/utils/docket && timeout 7500 python3 ~/.agents/skills/dispatch/scripts/closeout.py gate docket-t9p --gate-timeout 7200 --gate 'nice -n 19 env CARGO_BUILD_JOBS=3 RUST_TEST_THREADS=3 scripts/gate.sh'`.
- Report with the fix, test names, captures list, `Captured: <base> <head>` and `## Review notes`. Send `[docket-t9p report] PATH` to the coordinator. Don't push.
- After the final commit, record the listed gates for the paths you touched: `(cd ~/dev/utils/docket && python3 ~/dev/utils/skills/skills/dispatch/scripts/closeout.py gate docket-t9p --gate '<command>')`. Repeat `--gate` in order, one per command, no secrets. It runs in ~/dev/utils/docket-worktrees/docket-t9p-blocks-label. Report the exact command list and passing HEAD. If a gate fails, fix it and repeat at the new HEAD.
