# Brief: docket-t9p

## This build
- Ticket: docket-t9p
- Coordinator: Herdr terminal t805
- Worktree: ~/dev/utils/docket-worktrees/docket-t9p-blocks-label on design/docket-t9p-blocks-label
- Main checkout (ticket repo): ~/dev/utils/docket
- Build name (launch owner): docket-t9p-blocks-label
- Base: 45bd04121d79e31200185d90746133e2bb20f75c
- Report: ~/dev/utils/docket/builds/docket-t9p/report.md
- Test-session model: google-ai-ultra/gemini-4-neon

## Goal
Design round for docket-t9p. Show the owner, in pictures, a blocked ticket's Graph card with its "blocks N" label whole (today it is cut to "locks N" behind the ticket ID), and how the header fits ticket ID, label and status word. No product change is published or merged from this round.


## Read first
- `AGENTS.md`; `docket show docket-t9p` in `~/dev/utils/docket` (its How to check is the acceptance list).
- Today's cut label: `~/dev/utils/docket/builds/docket-yxv/evidence/before-n0r-wide-light.png` (docket-n0r.3 reads "locks 2", docket-n0r.5 "locks 4").
- The card header drawing in `crates/docket-window/src/graph/`.


## Tickets
docket-t9p

## Skills
- No tests: a throwaway prototype.
- `prototype` on this throwaway branch; `ux-critique` on the result.
- `verify-before-claiming`.


## Decisions already made
- A second copy for a "before" comparison is built outside the worktree (under `/var/tmp/<build name>/` or the build's scratch folder), never under its `.pi/`.
- The label is shown whole; if the header can't fit, the title side shortens, never the label's first letters.
- Up to two options, say which you recommend (for example: label on the ID line with the ID shortened; or label moved to its own spot on the card). Card size and positions stay as they are unless an option needs it, and then say so.
- Leave alone: line routing (docket-yxv, PR 610), card positions.
- States, each at 1600 wide light and 800 narrow dark: today (`before`) and each option, on the docket-n0r graph with its blocked cards.


## Scope and boundaries
- A throwaway prototype: no tests required, nothing kept.
- Stay in this worktree and branch. Never push or open a pull request. Questions to the coordinator with hc send. `git fetch` can fail from builds; use cached `origin/main`.
- Capture in a private headless Sway with a scratch copy of docket's tickets, never the owner's real window. Prefix cargo with `nice -n 19 env CARGO_BUILD_JOBS=3`.
- Running siblings: docket-s24.1/.3 and docket-n0r.2 are regating; docket-cuj (projects menu) and docket-yxv (Graph lines) are in review. No shared files expected beyond the graph module with yxv.


## Browser checks
None.


## Design
Design round: mockups only


## Done when
- No gate: a design round's branch is thrown away at retire and never published.
- Save each picture as `.pi/design/docket-t9p/<change>/<file>.png`, one folder per state and width. Every PNG basename is unique across all folders (for example `before-card-1600.png`, `a-card-1600.png`). Crop tightly to the cards. At most 12 pictures.
- Write a draft report at the report path first (option and change names, the findings, no Image: lines). Save `design-question.json` beside it: title, an ask that names every pictured change, options and recommendation.
- Send `[docket-t9p images] <folder>` with one line per picture to the coordinator.
- Once the coordinator returns the pinned commit, add one `Image:` line per picture in the order given and send `[docket-t9p report] PATH`.
- After the final commit, record the listed gates for the paths you touched: `(cd ~/dev/utils/docket && python3 ~/dev/utils/skills/skills/dispatch/scripts/closeout.py gate docket-t9p --gate '<command>')`. Repeat `--gate` in order, one per command, no secrets. It runs in ~/dev/utils/docket-worktrees/docket-t9p-blocks-label. Report the exact command list and passing HEAD. If a gate fails, fix it and repeat at the new HEAD.
