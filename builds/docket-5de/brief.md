# Brief: docket-5de

## This build
- Ticket: docket-5de
- Coordinator: Herdr terminal t2j6
- Worktree: ~/dev/utils/topbar on design/docket-5de-top-bar
- Main checkout (ticket repo): ~/dev/utils/docket
- Build name (launch owner): topbar
- Base: 9d4c274f6ca2c06c0f2a86c626ce7ad56c5a7cfc
- Report: ~/dev/utils/docket/builds/docket-5de/report.md
- Test-session model: openai-codex/gpt-6.2-sol

## Goal
Design round for docket-5de: reproduce the three top-bar faults on Linux at the widths that trigger them (a request button clipped mid-glyph, the selected project chip's content sitting about 2 px high, the Answered count's double space and parentheses), find the cause of each, and prepare named options with before/after pictures for the owner to pick from. No product change is published or merged.


## Read first
- `AGENTS.md`; `docket show docket-5de` in `~/dev/utils/docket`. The owner's capture came from work_mac and isn't kept anywhere; reproduce with made-up data only. Compare 41af53d4 with 4b7b2769 at the same width, as the ticket suggests.


## Tickets
docket-5de

## Skills
- `design-pack` for the named options and pictures; `ux-critique` on every option before handing it over.
- `prototype` for a throwaway branch (`design/docket-5de-top-bar`).
- `verify-before-claiming`.


## Decisions already made
- Never capture the owner's real window or any work_mac content; the repo is public. Use made-up project names.
- d9w (one Needs you tab, published as a PR, unmerged) removes the Answered tab. Show item 3 only if it still applies once d9w merges, and say so in the report.
- Where the cause has one obvious fix with no real choice (item 2's centring, for example), one option is enough; offer two only where there's a genuine fork, such as fitting versus collapsing the request buttons.
- Pictures go in builds/docket-5de/evidence/<change>/<option>.png plus before.png, at the owner's 1198 width and a narrower one, dark and light where it matters. Report the options, the change keys and the recommendation in builds/docket-5de/report.md and send me its path; I'll publish the pictures and file the question.


## Scope and boundaries
- Stay in this worktree and branch. Never push or open a pull request. Questions to the coordinator with hc send.
- The integration branch is `feat/docket-dnc.37.3-split-desk` (docket.toml work_branch), never main. When told the tip moved: `git fetch origin feat/docket-dnc.37.3-split-desk && git merge FETCH_HEAD`.


## Browser checks
None.


## Design
Design round: mockups only


## Done when
- No gate: a design round's branch is thrown away at retire and never published. Save each picture as .pi/design/<ticket>/<state-slug>/<option-slug>.png (every picture a distinct file; picture only states that differ between options, within 16 pictures), send `[docket-5de images] <folder>`, then write the report with one Image line per picture once the coordinator sends the pr-assets commit.
- Report sent as `[docket-5de report] PATH`.
- After the final commit, record the listed gates for the paths you touched: `(cd "~/dev/utils/docket" && python3 ~/dev/utils/skills/skills/dispatch/scripts/closeout.py gate docket-5de --gate '<command>')`. Repeat `--gate` in order, one per command, no secrets. It runs in ~/dev/utils/topbar. Report the exact command list and passing HEAD. If a gate fails, fix it and repeat at the new HEAD.
