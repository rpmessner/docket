# Brief: docket-xg4.38

## This build
- Ticket: docket-xg4.38
- Coordinator: Herdr terminal t4d6
- Worktree: ~/dev/utils/pictures on design/docket-xg4.38-pictures
- Main checkout (ticket repo): ~/dev/utils/docket
- Build name (launch owner): pictures
- Base: 40833877aa09603d4933ec455ff2bb578aa23583
- Report: ~/dev/utils/docket/builds/docket-xg4.38/report.md
- Test-session model: openai-codex/gpt-6.2-sol

## Goal
Design round for docket-xg4.38: picture how the window's Pull requests screen shows a pull request body with more than 16 pictures (for example 10 approved changes, 20 pictures), so every change can be seen before and after, however many there are. The body check's limit rises or goes with it. No product change is published or merged.


## Read first
- `AGENTS.md`; `docket show docket-xg4.38` in `~/dev/utils/docket`; docket-core `evidence::PICTURE_LIMIT` and design_review's body check; the window's pull request picture viewer (`crates/docket-window/src/pulls/images.rs`) and how a card shows its pictures today.
- docket-xg4.35's design question and evidence (`builds/docket-xg4.35/`): the real 10-change case that can't publish.


## Tickets
docket-xg4.38

## Skills
- `prototype` on branch `design/docket-xg4.38-pictures`; `design-pack`; `ux-critique` on every option; `ui-patterns` for loading, failed-image and partly-loaded states; `ux-laws` for how many pictures fit before paging.
- `verify-before-claiming`.


## Decisions already made
- The rule that every approved change shows before and after stays. Picture the screen with a 20-picture body (10 changes, made-up data) at 1198 dark and 658 light, plus today's 16-picture view as before.
- Real forks to offer as options, for example: pages of pictures with a pager; pictures grouped by change, each change a before/after row; a scrolling strip. Two or three options, at most 8 changes each. Say what happens on the card versus the opened picture viewer.
- Also say, in the report, what the body check's limit should become (a higher number, per-change, or none with a byte cap) and why; that's a data decision, not a picture.
- Pictures go in builds/docket-xg4.38/evidence/<change>/<option>.png plus before.png. Made-up data only. Report options, change keys and your recommendation in builds/docket-xg4.38/report.md and send me its path. The cached origin ref is current; builds can't fetch. Don't push.


## Scope and boundaries
- Stay in this worktree and branch. Never push or open a pull request. Questions to the coordinator with hc send.
- The integration branch is `feat/docket-dnc.37.3-split-desk` (docket.toml work_branch), never main. When told the tip moved: `git fetch origin feat/docket-dnc.37.3-split-desk && git merge FETCH_HEAD`.


## Browser checks
None.


## Design
Design round: mockups only


## Done when
- No gate: a design round's branch is thrown away at retire and never published. Save each picture as .pi/design/<ticket>/<state-slug>/<option-slug>.png (every picture a distinct file; picture only states that differ between options, within 16 pictures), send `[docket-xg4.38 images] <folder>`, then write the report with one Image line per picture once the coordinator sends the pr-assets commit.
- Report sent as `[docket-xg4.38 report] PATH`.
- After the final commit, record the listed gates for the paths you touched: `(cd "~/dev/utils/docket" && python3 ~/dev/utils/skills/skills/dispatch/scripts/closeout.py gate docket-xg4.38 --gate '<command>')`. Repeat `--gate` in order, one per command, no secrets. It runs in ~/dev/utils/pictures. Report the exact command list and passing HEAD. If a gate fails, fix it and repeat at the new HEAD.
