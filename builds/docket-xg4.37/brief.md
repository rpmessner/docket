# Brief: docket-xg4.37

## This build
- Ticket: docket-xg4.37
- Coordinator: Herdr terminal t2j6
- Worktree: ~/dev/utils/statusrest on design/docket-xg4.37-status-rest
- Main checkout (ticket repo): ~/dev/utils/docket
- Build name (launch owner): statusrest
- Base: 9d4c274f6ca2c06c0f2a86c626ce7ad56c5a7cfc
- Report: ~/dev/utils/docket/builds/docket-xg4.37/report.md
- Test-session model: openai-codex/gpt-6.2-sol

## Goal
Design round for docket-xg4.37: picture the rest of xg4.24's status vocabulary so the owner can pick before anything is built. Six items: (1) the All projects pull request bar says Mergeable instead of Ready; (2) epic rows show progress and count, plus Blocked when a child is blocked; (3) the reader's epic metadata uses the vocabulary instead of raw status; (4) footer parity: what the stalled chip counts; (5) the Machines and far ticket views' remote summary; (6) where a ticket waiting for a build slot sits on the Board. No product change is published or merged.


## Read first
- `AGENTS.md`; `docket show docket-xg4.37` (all its notes) and `builds/docket-xg4.24/report-r2.md` or its latest report (what xg4.24 built, and why these were left out) in `~/dev/utils/docket`. xg4.24 is PR #440 (unmerged): build your prototype on its branch `feat/docket-xg4.24-status-vocabulary` so the pictures show its marks.


## Tickets
docket-xg4.37

## Skills
- `prototype` on branch `design/docket-xg4.37-status-rest`; `design-pack` for options and change keys; `ux-critique` on every option.
- `verify-before-claiming`.


## Decisions already made
- Use xg4.24's picked marks (Pause bars for Stalled, Row badges for Children) and xg4.23's shared styles; don't reopen them.
- Offer two options only where there's a real fork (likely item 6: a capacity wait in Ready with a slot mark, or its own lane; and item 4: what the stalled chip counts). Where one answer follows from the vocabulary, picture just that one.
- Keep the picture count within docket's limit: at most 8 changes per option (16 pictures with before and after) until docket-xg4.38 lands. If you need more, split the round into two questions and say so in report.md.
- Pictures go in builds/docket-xg4.37/evidence/<change>/<option>.png plus before.png, wide dark (1198) and compact light (658). Made-up data only.
- Report the options, the change keys per item and your recommendations in builds/docket-xg4.37/report.md and send me its path. The cached origin ref is current; builds can't fetch. Don't push.


## Scope and boundaries
- Stay in this worktree and branch. Never push or open a pull request. Questions to the coordinator with hc send.
- The integration branch is `feat/docket-dnc.37.3-split-desk` (docket.toml work_branch), never main. When told the tip moved: `git fetch origin feat/docket-dnc.37.3-split-desk && git merge FETCH_HEAD`.


## Browser checks
None.


## Design
Design round: mockups only


## Done when
- No gate: a design round's branch is thrown away at retire and never published. Save each picture as .pi/design/<ticket>/<state-slug>/<option-slug>.png (every picture a distinct file; picture only states that differ between options, within 16 pictures), send `[docket-xg4.37 images] <folder>`, then write the report with one Image line per picture once the coordinator sends the pr-assets commit.
- Report sent as `[docket-xg4.37 report] PATH`.
- After the final commit, record the listed gates for the paths you touched: `(cd "~/dev/utils/docket" && python3 ~/dev/utils/skills/skills/dispatch/scripts/closeout.py gate docket-xg4.37 --gate '<command>')`. Repeat `--gate` in order, one per command, no secrets. It runs in ~/dev/utils/statusrest. Report the exact command list and passing HEAD. If a gate fails, fix it and repeat at the new HEAD.
