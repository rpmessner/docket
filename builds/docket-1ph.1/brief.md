# Brief: docket-1ph.1

## This build
- Ticket: docket-1ph.1
- Coordinator: Herdr terminal t2j6
- Worktree: ~/dev/utils/stepmark on design/docket-1ph.1-unreadable-step
- Main checkout (ticket repo): ~/dev/utils/docket
- Build name (launch owner): stepmark
- Base: 9d4c274f6ca2c06c0f2a86c626ce7ad56c5a7cfc
- Report: ~/dev/utils/docket/builds/docket-1ph.1/report.md
- Test-session model: openai-codex/gpt-6.2-sol

## Goal
Design round for docket-1ph.1: picture how Your steps shows a step record the window can't read (written by a newer docket, or damaged): the list still loads, other steps show normally, and that one says it can't be read with a hint to update docket; done and cannot-do aren't offered on it. No product change is published or merged.


## Read first
- `AGENTS.md`; `docket show docket-1ph.1` in `~/dev/utils/docket`. docket-yz6 (PR #449, unmerged) did the same for holds and questions: read its report `builds/docket-yz6/report-r2.md` and its approved pictures in `~/dev/utils/docket-assets/docket-yz6/` (Ticket mark) and reuse that warning style.


## Tickets
docket-1ph.1

## Skills
- `prototype` on branch `design/docket-1ph.1-unreadable-step` (start from yz6's branch `feat/docket-yz6-unreadable-hold` so the warning style is there); `design-pack`; `ux-critique` on every option.
- `verify-before-claiming`.


## Decisions already made
- Follow yz6's picked Ticket mark style; one option is enough unless there's a real fork about where the warning sits.
- d9w (#451, unmerged) folds Your steps into Needs you. Picture today's Your steps tab, and in report.md say how the same row would read in Needs you.
- Pictures go in builds/docket-1ph.1/evidence/<change>/<option>.png plus before.png, 1198 dark and 658 light. Made-up data only. Report the options, change keys and recommendation in builds/docket-1ph.1/report.md and send me its path. The cached origin ref is current; builds can't fetch. Don't push.


## Scope and boundaries
- Stay in this worktree and branch. Never push or open a pull request. Questions to the coordinator with hc send.
- The integration branch is `feat/docket-dnc.37.3-split-desk` (docket.toml work_branch), never main. When told the tip moved: `git fetch origin feat/docket-dnc.37.3-split-desk && git merge FETCH_HEAD`.


## Browser checks
None.


## Design
Design round: mockups only


## Done when
- No gate: a design round's branch is thrown away at retire and never published. Save each picture as .pi/design/<ticket>/<state-slug>/<option-slug>.png (every picture a distinct file; picture only states that differ between options, within 16 pictures), send `[docket-1ph.1 images] <folder>`, then write the report with one Image line per picture once the coordinator sends the pr-assets commit.
- Report sent as `[docket-1ph.1 report] PATH`.
- After the final commit, record the listed gates for the paths you touched: `(cd "~/dev/utils/docket" && python3 ~/dev/utils/skills/skills/dispatch/scripts/closeout.py gate docket-1ph.1 --gate '<command>')`. Repeat `--gate` in order, one per command, no secrets. It runs in ~/dev/utils/stepmark. Report the exact command list and passing HEAD. If a gate fails, fix it and repeat at the new HEAD.
