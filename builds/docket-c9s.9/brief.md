# Brief: docket-c9s.9

## This build
- Ticket: docket-c9s.9
- Coordinator: Herdr terminal t5cg
- Worktree: ~/dev/utils/docket-worktrees/docket-c9s.9-tab-shortcut-design on design/docket-c9s.9-tab-shortcut
- Main checkout (ticket repo): ~/dev/utils/docket
- Build name (launch owner): docket-c9s.9-tab-shortcut-design
- Base: 7a422b75ccd0770afece2a6110f3cbfde73ea1b8
- Report: ~/dev/utils/docket/builds/docket-c9s.9/report.md
- Test-session model: openai-codex/gpt-6.2-sol

## Goal
Design round for docket-c9s.9. Show the owner, in pictures, keyboard focus reaching a Board or Graph card's Open build shortcut ("Runs on <machine>") with a visible focus ring. The focus ring follows docket-c9s.4's picked design (question docket-q-5299d929a1b8f873, option "Card shortcut"). This round captures that ring as built, not new styles. The owner confirms before the real build. No product change is published or merged from this round.


## Read first
- `AGENTS.md`; `docket show docket-c9s.9` and `docket show docket-c9s.4` in `~/dev/utils/docket`.
- `docket question show docket-q-5299d929a1b8f873 --json`: the picked option and its pictures (the focus ring is in them).
- `builds/docket-c9s.4/report*.md` in the main checkout: its build found that the Board/Graph ticket pane has no general Tab handling. A pane-only tab group was tried and reverted: on the Graph, Shift+Tab then Tab landed on FocusId 28, not the shortcut (20). Don't repeat that attempt blind; find why.
- The kit's tab handling (`kit::tab_key`) and the card shortcut as merged on `main` with docket-c9s.4.


## Tickets
docket-c9s.9

## Skills
- `prototype` on this throwaway branch: make Tab and Shift+Tab really reach the shortcut on both panes, so the pictures show real focus, not a painted ring.
- `ux-critique` on the result: is the ring visible enough in both themes, and is the tab order what a keyboard user expects?
- `verify-before-claiming`.


## Decisions already made
- The ring's look comes from c9s.4's pick. If it can't be matched exactly, say what differs and why. Offer an alternative only if the picked look fails against a background, and show both then.
- In the report, propose the tab order (which stops, in which order, on each pane). Say how the real build will pin it with a test.
- States, each at 1198 dark and 658 light, plus `before.png` (today: focus never reaches the shortcut):
  - Board, the shortcut focused after Tab;
  - Graph, the shortcut focused after Shift+Tab from the next stop;
  - the card's own focus just before the shortcut, to show the order.


## Scope and boundaries
- A throwaway prototype: no tests required, nothing kept.
- Stay in this worktree and branch. Never push or open a pull request. Questions to the coordinator with hc send. `git fetch` can fail on SSH from builds; use cached `origin/main`.
- Capture in a private headless Sway with made-up data, never the owner's real window. The machine is loaded: prefix cargo with `nice -n 19 env CARGO_BUILD_JOBS=3`.
- Sibling: docket-e7x.7 (Mac updater scripts, no overlap).


## Browser checks
None.


## Design
Design round: mockups only


## Done when
- No gate: a design round's branch is thrown away at retire and never published.
- Save each picture as `.pi/design/docket-c9s.9/<change>/<option-slug>.png`. Use one folder per state and width (e.g. `board-tab-1198-dark`), with `before.png` in each folder. Crop tightly to the card and its neighbours. At most 16 pictures.
- Send `[docket-c9s.9 images] <folder>` with one line per picture saying what it shows.
- Save `design-question.json` beside the report (builds can't run `docket question`): title, ask, options, recommendation.
- Once I return the pinned commit, write the report. Include:
  - the tab order;
  - why the earlier pane-only attempt landed on the wrong stop;
  - your `ux-critique` findings;
  - your recommendation;
  - one `Image:` line per picture, in the order I give.
- Report sent as `[docket-c9s.9 report] PATH`.
- After the final commit, record the listed gates for the paths you touched: `(cd "~/dev/utils/docket" && python3 ~/dev/utils/skills/skills/dispatch/scripts/closeout.py gate docket-c9s.9 --gate '<command>')`. Repeat `--gate` in order, one per command, no secrets. It runs in ~/dev/utils/docket-worktrees/docket-c9s.9-tab-shortcut-design. Report the exact command list and passing HEAD. If a gate fails, fix it and repeat at the new HEAD.
