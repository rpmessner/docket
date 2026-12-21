# Brief: docket-p9m.13

## This build
- Ticket: docket-p9m.13
- Coordinator: Herdr terminal t2j6
- Worktree: ~/dev/utils/pullstates on design/docket-p9m.13-pull-states
- Main checkout (ticket repo): ~/dev/utils/docket
- Build name (launch owner): pullstates
- Base: 9d4c274f6ca2c06c0f2a86c626ce7ad56c5a7cfc
- Report: ~/dev/utils/docket/builds/docket-p9m.13/report.md
- Test-session model: openai-codex/gpt-6.2-sol

## Goal
Design round for docket-p9m.13: picture how the Pull requests screen shows three states, so the owner can pick before anything is built: a carried approval (Approved, with a line naming the carry), an open blocker (a line under the status; Approve stays available), and a release-branch pull request (managed on GitHub, no Approve). No product change is published or merged.


## Read first
- `AGENTS.md`; `docket show docket-p9m.13`; `docs/specs/merge-strategy.md` decision 24 and its design pack beside it, in `~/dev/utils/docket`. `docket pull show URL --json` reasons (approval_carried, release_branch, records_only) are the source of each state.


## Tickets
docket-p9m.13

## Skills
- `prototype` on branch `design/docket-p9m.13-pull-states`; `design-pack` for options and change keys; `ux-critique` on every option.
- `verify-before-claiming`.


## Decisions already made
- The verdict logic isn't changing; this is presentation only. Approve stays available on blocked rows.
- Unmerged neighbours change the same card: xg4.35 (built, held) trims the card's padding and moves Copy number into its header; xg4.13 (#450) aligns the card's right-edge controls; xg4.25 (#443) queues cards across projects; d9w (#451) moves Pull requests into Needs you. Picture the states on today's card and say in report.md how each would sit in Needs you; don't redesign the card.
- Offer two options only where there's a real fork (for example where the carry line sits, or how 'managed on GitHub' reads); picture one where the spec already decides.
- Keep within docket's limit: at most 8 changes per option until docket-xg4.38 lands. Pictures go in builds/docket-p9m.13/evidence/<change>/<option>.png plus before.png, 1198 dark and 658 light. Made-up data only.
- Report options, change keys and your recommendation in builds/docket-p9m.13/report.md and send me its path. The cached origin ref is current; builds can't fetch. Don't push.


## Scope and boundaries
- Stay in this worktree and branch. Never push or open a pull request. Questions to the coordinator with hc send.
- The integration branch is `feat/docket-dnc.37.3-split-desk` (docket.toml work_branch), never main. When told the tip moved: `git fetch origin feat/docket-dnc.37.3-split-desk && git merge FETCH_HEAD`.


## Browser checks
None.


## Design
Design round: mockups only


## Done when
- No gate: a design round's branch is thrown away at retire and never published. Save each picture as .pi/design/<ticket>/<state-slug>/<option-slug>.png (every picture a distinct file; picture only states that differ between options, within 16 pictures), send `[docket-p9m.13 images] <folder>`, then write the report with one Image line per picture once the coordinator sends the pr-assets commit.
- Report sent as `[docket-p9m.13 report] PATH`.
- After the final commit, record the listed gates for the paths you touched: `(cd "~/dev/utils/docket" && python3 ~/dev/utils/skills/skills/dispatch/scripts/closeout.py gate docket-p9m.13 --gate '<command>')`. Repeat `--gate` in order, one per command, no secrets. It runs in ~/dev/utils/pullstates. Report the exact command list and passing HEAD. If a gate fails, fix it and repeat at the new HEAD.
