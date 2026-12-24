# Brief: docket-c9s.7

## This build
- Ticket: docket-c9s.7
- Coordinator: Herdr terminal t5cg
- Worktree: ~/dev/utils/docket-worktrees/docket-c9s.7-provenance on design/docket-c9s.7-provenance
- Main checkout (ticket repo): ~/dev/utils/docket
- Build name (launch owner): docket-c9s.7-provenance
- Base: f8e364126ac4675e58befc9342632ba623d49a88
- Report: ~/dev/utils/docket/builds/docket-c9s.7/report.md
- Test-session model: openai-codex/gpt-6.2-sol

## Goal
Design round for docket-c9s.7. Draw pictures of a Work approvals row's Origin line saying who raised the ticket, from what (an owner chat, an Inbox message, a build's report, another ticket) and when. Propose the ticket record field that carries it. The owner picks before anything is built. No product change is published or merged from this round.


## Read first
- `AGENTS.md`; `docket show docket-c9s.7` in `~/dev/utils/docket`.
- How tickets are filed and stored (`docket new`, the ticket front matter, `discovered_from`) and the Inbox link. In the report, propose the optional provenance field (who, source kind, source reference, when). Say how `docket new` callers would pass it, and what an old ticket shows.
- docket-c9s.3 (Work approvals Compact lines; built, not merged; branch `feat/docket-c9s.3-work-context`) is the row this extends. Its Origin line today reads "From <source ID> · <title> · Filed <date>". Read its branch, `builds/docket-c9s.3/report-r2.md` and its evidence, and prototype on top of that look. Don't merge it.


## Tickets
docket-c9s.7

## Skills
- `design-pack` for the named options; `prototype` on this throwaway branch; `ux-critique` on each option; `ui-patterns` for wording.
- `verify-before-claiming`.


## Decisions already made
- Never guess provenance for old tickets: they keep "Filed <date>".
- Show at least two clearly different presentations. For example: one Origin line such as "Raised by Ryan in owner chat · Dec 18", versus who and source on two labelled lines.
- States:
  - raised by the owner in a chat;
  - from an Inbox message;
  - from a build's report (discovered from another ticket);
  - an old ticket with no provenance.

  At 1198 dark and 658 light, plus `before.png`.


## Scope and boundaries
- A throwaway prototype: no tests required, nothing kept.
- Stay in this worktree and branch. Never push or open a pull request. Questions to the coordinator with hc send. `git fetch` can fail on SSH from builds; use cached `origin/main`.
- Your base is `main` (f8e36412). The machine is loaded: prefix cargo with `nice -n 19 env CARGO_BUILD_JOBS=3`.
- Sibling design round: docket-c9s.6 (the Queue line on the same row).


## Browser checks
None.


## Design
Design round: mockups only


## Done when
- No gate: a design round's branch is thrown away at retire and never published.
- Save each picture as `.pi/design/docket-c9s.7/<change>/<option-slug>.png`. Use one folder per change and width (e.g. `owner-chat-1198-dark`), with `before.png` in each folder. Use made-up data and crop tightly to the row. At most 16 pictures.
- Send `[docket-c9s.7 images] <folder>` with one line per picture saying what differs.
- Once I return the pinned commit, write the report: what each option does in one sentence, the record proposal, your `ux-critique` findings, your recommendation, and one `Image:` line per picture, in the order I give.
- Report sent as `[docket-c9s.7 report] PATH`.
- After the final commit, record the listed gates for the paths you touched: `(cd "~/dev/utils/docket" && python3 ~/dev/utils/skills/skills/dispatch/scripts/closeout.py gate docket-c9s.7 --gate '<command>')`. Repeat `--gate` in order, one per command, no secrets. It runs in ~/dev/utils/docket-worktrees/docket-c9s.7-provenance. Report the exact command list and passing HEAD. If a gate fails, fix it and repeat at the new HEAD.
