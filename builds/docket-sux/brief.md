# Brief: docket-sux

## This build
- Ticket: docket-sux
- Coordinator: Herdr terminal t2j6
- Worktree: ~/dev/utils/docket-sux on design/docket-sux-pr-type
- Main checkout (ticket repo): ~/dev/utils/docket
- Build name (launch owner): sux
- Base: d5c0f73e0f7fc0bd56032102ffec4cec8bbb87b0
- Report: ~/dev/utils/docket/builds/docket-sux/report.md
- Test-session model: openai-codex/gpt-6.2-sol

## Goal
Design round for docket-sux: picture how each Pull requests card shows its project type and, for personal and prototyping, what it still needs before it merges without Approve (e.g. 'waiting for review at this head', 'needs Approve: changes protected paths'); the list empties as gate and review land; a production card looks as today. No product change is published or merged.


## Read first
- `AGENTS.md`; `docket show docket-sux` in `~/dev/utils/docket`; docket-bzn's report under builds/docket-bzn/ (PR #423, merged: the typed verdict and its reasons, which this displays); the Pull requests screen code and its current captures; krs's open pictures in `~/dev/utils/docket-assets/docket-krs/` (same cards, pending pick) so options don't fight it.


## Tickets
docket-sux

## Skills
- `prototype` on branch `design/docket-sux-pr-type`; `design-pack`; `ux-critique` on every option; `ui-patterns` for the copy.
- `verify-before-claiming`.


## Decisions already made
- Words come from the verdict's reasons; don't invent states the verdict can't report. Offer 2 options only if there's a real fork (e.g. inline chip vs a needs line under the title); recommend one.
- Pictures go in builds/docket-sux/evidence/<change>/<option>.png plus before.png, 1198 dark and 658 light. Made-up data only. Report the options, change keys and recommendation in builds/docket-sux/report.md and send me its path. The cached origin ref is current; builds can't fetch. Don't push.


## Scope and boundaries
- Stay in this worktree and branch. Never push or open a pull request. Questions to the coordinator with hc send.
- The integration branch is `feat/docket-dnc.37.3-split-desk` (docket.toml work_branch), never main. When told the tip moved: `git fetch origin feat/docket-dnc.37.3-split-desk && git merge FETCH_HEAD`.


## Browser checks
None.


## Design
Design round: mockups only


## Done when
- No gate: a design round's branch is thrown away at retire and never published. Save each picture as .pi/design/<ticket>/<state-slug>/<option-slug>.png (every picture a distinct file; picture only states that differ between options, within 16 pictures), send `[docket-sux images] <folder>`, then write the report with one Image line per picture once the coordinator sends the pr-assets commit.
- Report sent as `[docket-sux report] PATH`.
- After the final commit, record the listed gates for the paths you touched: `(cd "~/dev/utils/docket" && python3 ~/dev/utils/skills/skills/dispatch/scripts/closeout.py gate docket-sux --gate '<command>')`. Repeat `--gate` in order, one per command, no secrets. It runs in ~/dev/utils/docket-sux. Report the exact command list and passing HEAD. If a gate fails, fix it and repeat at the new HEAD.
