# Brief: docket-1ph.11

## This build
- Ticket: docket-1ph.11
- Coordinator: Herdr terminal t5cg
- Worktree: ~/dev/utils/docket-1ph.11-chat-support on proto/docket-1ph.11-chat-support
- Main checkout (ticket repo): ~/dev/utils/docket
- Build name (launch owner): docket-1ph.11-chat-support
- Base: 29730edbf4c0191cd17c404208c147a63857b16d
- Report: ~/dev/utils/docket/builds/docket-1ph.11/report.md
- Test-session model: openai-codex/gpt-6.2-sol

## Goal
Design round for docket-1ph.11: pictures of the window on a machine whose coordinator-start cannot start an issue chat: no card offers "Chat about this" or "Retry chat" as a button that always fails; one notice says once what is out of date and what to install. The owner picks before anything is built. No product change is published or merged from this round.


## Read first
- `AGENTS.md`; `docket show docket-1ph.11` in `~/dev/utils/docket`.
- The chat buttons on question, step and pull request cards and how the window starts an issue chat (`crates/docket-window/src/issue_chat.rs`); how coordinator-start reports its options (`coordinator-start --help` in the skills repo; read only).
- docket-nwi.35's consumer contract (`builds/docket-nwi.35/report.md`): a consumer declaring the version it supports. Say in the report whether the capability check should come from that declaration rather than from parsing the launcher's help.


## Tickets
docket-1ph.11

## Skills
- `design-pack` for the named options; `prototype` on this throwaway branch; `ux-critique` on each option; `ui-patterns` for the notice wording.
- `verify-before-claiming`.


## Decisions already made
- Learn the capability once, not by a failed launch per click, and without starting anything.
- Show at least two clearly different options for what a card shows in place of the button (for example: no button, with the notice only in one place; or a disabled button whose reason is beside it, plus the one notice) and where the one notice sits. One button does one thing; no tab bars.
- States, with made-up data: a pull request card and a question card on a machine without issue chat support; the same cards with support (unchanged). At 1198 dark and 658 light, plus `before.png` per state (today: a working-looking button).
- Crop every picture tightly to the card or the notice, so options differ at a glance. At most 16 pictures in total.
- Native window captures in private headless Sway, made-up data, never the owner's window; use a fake coordinator-start. Pictures go in `.pi/design/docket-1ph.11/<state>/<option>.png`. Send me the folder; I publish them. Don't push.


## Scope and boundaries
- A throwaway prototype; no tests required, nothing kept. The launcher lives in the skills repo: do not edit it.
- Stay in this worktree and branch. Never push or open a pull request. Questions to the coordinator with hc send.
- Your base is `main` (29730edb). The machine is heavily loaded: prefix cargo with `nice -n 19 env CARGO_BUILD_JOBS=3`.
- Running siblings: docket-1ph.10 (failed delivery pictures round), docket-c9s.3 and docket-c9s.4 (pictures rounds), docket-xg4.42. Others: docket-nwi.32, docket-nwi.33.


## Browser checks
None.


## Design
Design round: mockups only


## Done when
- No gate: a design round's branch is thrown away at retire and never published. Save each picture as `.pi/design/docket-1ph.11/<state-slug>/<option-slug>.png` (every picture a distinct file), send `[docket-1ph.11 images] <folder>` with one line per picture saying what differs, then write the report with what each option does in one sentence, how the capability would be learned, your `ux-critique` findings and recommendation.
- Report sent as `[docket-1ph.11 report] PATH`.
- After the final commit, record the listed gates for the paths you touched: `(cd "~/dev/utils/docket" && python3 ~/dev/utils/skills/skills/dispatch/scripts/closeout.py gate docket-1ph.11 --gate '<command>')`. Repeat `--gate` in order, one per command, no secrets. It runs in ~/dev/utils/docket-1ph.11-chat-support. Report the exact command list and passing HEAD. If a gate fails, fix it and repeat at the new HEAD.
