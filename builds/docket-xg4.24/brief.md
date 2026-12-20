# Brief: docket-xg4.24

## This build
- Ticket: docket-xg4.24
- Coordinator: Herdr terminal t2j6
- Worktree: ~/dev/utils/statusvocab on design/docket-xg4.24-status-vocab
- Main checkout (ticket repo): ~/dev/utils/docket
- Build name (launch owner): statusvocab
- Base: 793ad20291e89ba9098e58b966c2a83f140f1ef5
- Report: ~/dev/utils/docket/builds/docket-xg4.24/report.md
- Test-session model: openai-codex/gpt-6.2-sol

## Goal
Design round: picture options for the two parts of the status vocabulary the owner sees first: the Stalled mark on ticket views (List, Board, Graph, Timeline, reader) and the reader's Children list with its states and the epic progress count. Mockups only: no product code merged, nothing published.


## Read first
- tickets/docket-xg4.24.md
- the approved spec, which is only on a local branch: git show spec/docket-xg4.16-status-vocabulary:docs/specs/status-vocabulary.md (and any design pack beside it on that branch)
- docket-xg4.23's shared styles (git log --oneline --grep xg4.23) and how each ticket view shows a state today in crates/docket-window
- the design-pack, ux-critique and ui-patterns skills
- AGENTS.md (headless sway for captures, never the owner's desktop; made-up data only)


## Tickets
docket-xg4.24

## Skills
- design-pack
- prototype
- ux-critique
- ui-patterns


## Decisions already made
- Prototype on a throwaway branch by changing the real views with made-up tickets in all five states (Blocked, Ready, Building, Stalled, Done), and capture the real window in headless sway. Don't draw pictures by hand.
- Offer 2 named options for the Stalled mark and the Children list that differ in a way the owner can see. Picture each option on the views where they differ (for example list-row, board-card, graph-node, reader-children), at most 8 changes, so the question stays within 16 pictures. Name views that look the same in both in the report without pictures.
- Use the spec's words and order exactly; flag any copy you'd change as a separate suggestion.
- The owner has a pending spec ticket (docket-aig) to rethink what 'stalled' means; draw this round to the approved spec, and note in the report anything that would change if 'Stalled' were renamed.
- Never commit to the base branch, push, publish or open a pull request.


## Scope and boundaries
- Stay in this worktree and branch. Never push or open a pull request. Questions to the coordinator with hc send.
- The integration branch is `feat/docket-dnc.37.3-split-desk` (docket.toml work_branch), never main. When told the tip moved: `git fetch origin feat/docket-dnc.37.3-split-desk && git merge FETCH_HEAD`.


## Browser checks
None.


## Design
Design round: mockups only


## Done when
- No gate: a design round's branch is thrown away at retire and never published. Save each picture as .pi/design/<ticket>/<state-slug>/<option-slug>.png (every picture a distinct file; picture only states that differ between options, within 16 pictures), send `[docket-xg4.24 images] <folder>`, then write the report with one Image line per picture once the coordinator sends the pr-assets commit.
- Report sent as `[docket-xg4.24 report] PATH`.
- After the final commit, record the listed gates for the paths you touched: `(cd "~/dev/utils/docket" && python3 ~/dev/utils/skills/skills/dispatch/scripts/closeout.py gate docket-xg4.24 --gate '<command>')`. Repeat `--gate` in order, one per command, no secrets. It runs in ~/dev/utils/statusvocab. Report the exact command list and passing HEAD. If a gate fails, fix it and repeat at the new HEAD.
