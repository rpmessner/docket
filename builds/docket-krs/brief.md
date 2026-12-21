# Brief: docket-krs

## This build
- Ticket: docket-krs
- Coordinator: Herdr terminal t2j6
- Worktree: ~/dev/utils/undelivered on design/docket-krs-undelivered
- Main checkout (ticket repo): ~/dev/utils/docket
- Build name (launch owner): undelivered
- Base: 9d4c274f6ca2c06c0f2a86c626ce7ad56c5a7cfc
- Report: ~/dev/utils/docket/builds/docket-krs/report.md
- Test-session model: openai-codex/gpt-6.2-sol

## Goal
Design round for docket-krs: picture how a pull request card shows an approval whose notice docket gave up delivering (the retry cap was reached and delivery is uncertain), so the owner knows the coordinator may not have heard, and how it clears after a later successful resend. No product change is published or merged.


## Read first
- `AGENTS.md`; `docket show docket-krs` in `~/dev/utils/docket`; docket-8cn's and docket-8pu's reports under `builds/` (the retry cap and the deferred-notice store's capped state).


## Tickets
docket-krs

## Skills
- `prototype` on branch `design/docket-krs-undelivered`; `design-pack`; `ux-critique` on every option; `ui-patterns` for the wording of the not-delivered state and whether it offers a resend.
- `verify-before-claiming`.


## Decisions already made
- Retry timing, the cap, and notice wording and routing don't change. Picture: the card after a delivered approval (unchanged), after the cap with the notice not delivered, and after a later resend succeeds.
- Unmerged neighbours change the same card: xg4.35 (held; trims padding, Copy number into the header), xg4.13 (#450; right-edge insets), p9m.13 (design picked soon: carry and blocker lines under the status), d9w (#451; Pull requests move into Needs you). Picture on today's card and put the new line where p9m.13's lines go (under the status) unless you have a better reason.
- Offer two options only where there's a real fork (for example whether the card offers a Resend control). At most 8 changes per option. Pictures go in builds/docket-krs/evidence/<change>/<option>.png plus before.png, 1198 dark and 658 light. Made-up data only.
- Report options, change keys and your recommendation in builds/docket-krs/report.md and send me its path. The cached origin ref is current; builds can't fetch. Don't push.


## Scope and boundaries
- Stay in this worktree and branch. Never push or open a pull request. Questions to the coordinator with hc send.
- The integration branch is `feat/docket-dnc.37.3-split-desk` (docket.toml work_branch), never main. When told the tip moved: `git fetch origin feat/docket-dnc.37.3-split-desk && git merge FETCH_HEAD`.


## Browser checks
None.


## Design
Design round: mockups only


## Done when
- No gate: a design round's branch is thrown away at retire and never published. Save each picture as .pi/design/<ticket>/<state-slug>/<option-slug>.png (every picture a distinct file; picture only states that differ between options, within 16 pictures), send `[docket-krs images] <folder>`, then write the report with one Image line per picture once the coordinator sends the pr-assets commit.
- Report sent as `[docket-krs report] PATH`.
- After the final commit, record the listed gates for the paths you touched: `(cd "~/dev/utils/docket" && python3 ~/dev/utils/skills/skills/dispatch/scripts/closeout.py gate docket-krs --gate '<command>')`. Repeat `--gate` in order, one per command, no secrets. It runs in ~/dev/utils/undelivered. Report the exact command list and passing HEAD. If a gate fails, fix it and repeat at the new HEAD.
