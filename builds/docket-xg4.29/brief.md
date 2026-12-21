# Brief: docket-xg4.29

## This build
- Ticket: docket-xg4.29
- Coordinator: Herdr terminal t2j6
- Worktree: ~/dev/utils/docket-xg4.29 on design/docket-xg4.29-footer-scope
- Main checkout (ticket repo): ~/dev/utils/docket
- Build name (launch owner): footer29
- Base: 510bee7d1d65cfd83706191a74b4ffc7bb5b547f
- Report: ~/dev/utils/docket/builds/docket-xg4.29/report.md
- Test-session model: openai-codex/gpt-6.2-sol

## Goal
Design round for docket-xg4.29: picture the approved footer spec (docs/specs/footer-scope.md on branch spec/docket-xg4.21-footer): '7 running in all projects', 'Limit for all projects: 10', 'docket: 2 of 3', 'Global coordinator · Live' with the address only in the tip, 'Start epic coordinator' / 'Start global coordinator', and 'N stalled' as a button opening List filtered to Stalled; at 658 labels shorten with scope in the tip; one row at 1198. No product change is published or merged.


## Read first
- `AGENTS.md`; `docket show docket-xg4.29` in `~/dev/utils/docket`; `git show origin/spec/docket-xg4.21-footer:docs/specs/footer-scope.md` and its design pack; the current footer, which now includes xg4.34 (footer on one line, #441) and xg4.24 (status vocabulary and Stalled filter, #440), both just merged into the tip.


## Tickets
docket-xg4.29

## Skills
- `prototype` on branch `design/docket-xg4.29-footer-scope`; `design-pack`; `ux-critique` on every option; `ui-patterns` for copy.
- `verify-before-claiming`.


## Decisions already made
- The words are already approved in the spec. Picture them; offer options only where the spec leaves layout open, such as what shortens first at 658. Recommend one option.
- The open pictures for xg4.37.2 (footer chip) are in `~/dev/utils/docket-assets/docket-xg4.37.2/`; don't contradict them, and say in report.md where they interact.
- Pictures go in builds/docket-xg4.29/evidence/<change>/<option>.png plus before.png, 1198 dark and 658 light. Made-up data only. Report the options, change keys and recommendation in builds/docket-xg4.29/report.md and send me its path. The cached origin ref is current; builds can't fetch. Don't push.


## Scope and boundaries
- Stay in this worktree and branch. Never push or open a pull request. Questions to the coordinator with hc send.
- The integration branch is `feat/docket-dnc.37.3-split-desk` (docket.toml work_branch), never main. When told the tip moved: `git fetch origin feat/docket-dnc.37.3-split-desk && git merge FETCH_HEAD`.


## Browser checks
None.


## Design
Design round: mockups only


## Done when
- No gate: a design round's branch is thrown away at retire and never published. Save each picture as .pi/design/<ticket>/<state-slug>/<option-slug>.png (every picture a distinct file; picture only states that differ between options, within 16 pictures), send `[docket-xg4.29 images] <folder>`, then write the report with one Image line per picture once the coordinator sends the pr-assets commit.
- Report sent as `[docket-xg4.29 report] PATH`.
- After the final commit, record the listed gates for the paths you touched: `(cd "~/dev/utils/docket" && python3 ~/dev/utils/skills/skills/dispatch/scripts/closeout.py gate docket-xg4.29 --gate '<command>')`. Repeat `--gate` in order, one per command, no secrets. It runs in ~/dev/utils/docket-xg4.29. Report the exact command list and passing HEAD. If a gate fails, fix it and repeat at the new HEAD.
