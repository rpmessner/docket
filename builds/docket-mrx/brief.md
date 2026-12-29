# Brief: docket-mrx

## This build
- Ticket: docket-mrx
- Coordinator: Herdr terminal t5cg
- Worktree: ~/dev/utils/docket-mrx-coord-controls on proto/docket-mrx-coord-controls
- Main checkout (ticket repo): ~/dev/utils/docket
- Build name (launch owner): docket-mrx-coord-controls
- Base: 29730edbf4c0191cd17c404208c147a63857b16d
- Report: ~/dev/utils/docket/builds/docket-mrx/report.md
- Test-session model: openai-codex/gpt-6.2-sol

## Goal
Design round for docket-mrx: pictures of a footer whose coordinator controls always say what they start, where the repo coordinator and its chat can always be reached whichever ticket is selected, and an initiative coordinator has its own clearly named control. The owner picks before anything is built. No product change is published or merged from this round.


## Read first
- `AGENTS.md`; `docket show docket-mrx` in `~/dev/utils/docket`, including the owner's words: "the focus/start button sometimes launches chat, sometimes doesn't … I can't tell the difference, they're both in the same place", and earlier in owner chat: "having the same button do two different things depending on what you have 'selected' isn't great ux".
- The footer status slot: `crates/docket-window/src/view.rs`, `connection.rs`, `connection/initiative.rs` on `main`.
- docket-xg4.42's narrow-footer options (Condense / Wrap; question docket-q-2aebe0f881676580, `builds/docket-xg4.42/report.md`): the footer is tight; design so either pick still fits.


## Tickets
docket-mrx

## Skills
- `design-pack` for the named options; `prototype` on this throwaway branch; `ux-critique` on each option; `ui-patterns` for the button labels.
- `verify-before-claiming`.


## Decisions already made
- One button does one thing. The repo coordinator control is reachable with any selection. Each control's label says what it starts or focuses (for example "Start repo coordinator", "Focus Atlas release coordinator"), and the tab that opens matches it.
- What coordinator-start does, initiative coordinators themselves, and the global control do not change.
- Show at least two clearly different options (for example: repo and initiative controls side by side; or the repo control fixed with the initiative one as a labelled menu or chip).
- States, with made-up data: repo coordinator live and absent; initiative coordinator live and absent; both combined with an initiative ticket selected. At 1198 dark and 658 light, plus `before.png` per state (today: the initiative line replaces the repo controls).
- Crop every picture tightly to the footer, so options differ at a glance. At most 16 pictures in total.
- Native window captures in private headless Sway, made-up data, never the owner's window or Herdr. Pictures go in `.pi/design/docket-mrx/<state>/<option>.png`. Send me the folder; I publish them. Don't push.


## Scope and boundaries
- A throwaway prototype; no tests required, nothing kept.
- Stay in this worktree and branch. Never push or open a pull request. Questions to the coordinator with hc send.
- Your base is `main` (29730edb). The machine is heavily loaded: prefix cargo with `nice -n 19 env CARGO_BUILD_JOBS=3`.
- Running siblings: docket-c9s.4 (open build session, pictures done), docket-nwi.43, docket-nwi.41, docket-vra.


## Browser checks
None.


## Design
Design round: mockups only


## Done when
- No gate: a design round's branch is thrown away at retire and never published. Save each picture as `.pi/design/docket-mrx/<state-slug>/<option-slug>.png` (every picture a distinct file), send `[docket-mrx images] <folder>` with one line per picture saying what differs, then write the report with what each option does in one sentence, how each fits with either narrow-footer pick, your `ux-critique` findings and recommendation.
- Report sent as `[docket-mrx report] PATH`.
- After the final commit, record the listed gates for the paths you touched: `(cd "~/dev/utils/docket" && python3 ~/dev/utils/skills/skills/dispatch/scripts/closeout.py gate docket-mrx --gate '<command>')`. Repeat `--gate` in order, one per command, no secrets. It runs in ~/dev/utils/docket-mrx-coord-controls. Report the exact command list and passing HEAD. If a gate fails, fix it and repeat at the new HEAD.
