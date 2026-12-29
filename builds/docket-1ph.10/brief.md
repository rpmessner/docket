# Brief: docket-1ph.10

## This build
- Ticket: docket-1ph.10
- Coordinator: Herdr terminal t5cg
- Worktree: ~/dev/utils/docket-1ph.10-delivery on proto/docket-1ph.10-delivery
- Main checkout (ticket repo): ~/dev/utils/docket
- Build name (launch owner): docket-1ph.10-delivery
- Base: 29730edbf4c0191cd17c404208c147a63857b16d
- Report: ~/dev/utils/docket/builds/docket-1ph.10/report.md
- Test-session model: openai-codex/gpt-6.2-sol

## Goal
Design round for docket-1ph.10: pictures of how a failed delivery (an answer, approval or Go mark that did not reach the coordinator) appears where the owner already looks, with its fix one click away: an item on the Review desk and in its count, plus a project tab ! whose tooltip says what is wrong and where to fix it in terms of today's screens. The owner picks before anything is built. No product change is published or merged from this round.


## Read first
- `AGENTS.md`; `docket show docket-1ph.10` in `~/dev/utils/docket`, especially the owner's note of 2026-12-21 ("there's zero discoverability on a problem like this"): a failed delivery is itself something that needs him; while one exists the desk must not say "Nothing is waiting on you."
- `repo_button` and `connection_text` in `crates/docket-window/src/view.rs`; `warning_text` in `crates/docket-window/src/wake.rs`; the Review desk and its History view on `main`; docket-krs (pull request card shows undelivered approvals).


## Tickets
docket-1ph.10

## Skills
- `design-pack` for the named options; `prototype` on this throwaway branch; `ux-critique` on each option; `ui-patterns` for the wording of the item, its fix button and the tooltip.
- `verify-before-claiming`.


## Decisions already made
- A failed delivery is a Review desk item, counted in the desk's needs-you count, with its fix (Resend) on the item itself. "Nothing is waiting on you." never shows while one exists.
- The tab's ! tooltip includes the warning sentence, not only the coordinator line, and names a control reachable from the Review desk. Check every sentence in `warning_text` against today's screens; list the ones that name screens that no longer exist (Questions, Go, Work approvals) and what each should say.
- Show at least two clearly different options for the desk item (for example: its own row at the top of the desk; or a section with a heading like "Not delivered"). No tab bars; one button does one thing.
- States, with made-up data: one undelivered answer; one undelivered answer plus an ordinary waiting item; the tab tooltip. At 1198 dark and 658 light, plus `before.png` per state (today: the desk says nothing, the tab shows ! with only the coordinator line).
- Crop every picture tightly to the desk or the tab and its tooltip, so options differ at a glance. At most 16 pictures in total.
- Native window captures in private headless Sway, made-up data, never the owner's window. Pictures go in `.pi/design/docket-1ph.10/<state>/<option>.png`. Send me the folder; I publish them. Don't push.


## Scope and boundaries
- A throwaway prototype; no tests required, nothing kept.
- Stay in this worktree and branch. Never push or open a pull request. Questions to the coordinator with hc send.
- Your base is `main` (29730edb). The machine is heavily loaded: prefix cargo with `nice -n 19 env CARGO_BUILD_JOBS=3`.
- Running siblings: docket-c9s.3 and docket-c9s.4 (pictures rounds), docket-xg4.42 (footer pictures round). Others: docket-e7x.5, docket-nwi.32, docket-nwi.33.


## Browser checks
None.


## Design
Design round: mockups only


## Done when
- No gate: a design round's branch is thrown away at retire and never published. Save each picture as `.pi/design/docket-1ph.10/<state-slug>/<option-slug>.png` (every picture a distinct file), send `[docket-1ph.10 images] <folder>` with one line per picture saying what differs, then write the report with what each option does in one sentence, the `warning_text` sentence audit, your `ux-critique` findings and recommendation.
- Report sent as `[docket-1ph.10 report] PATH`.
- After the final commit, record the listed gates for the paths you touched: `(cd "~/dev/utils/docket" && python3 ~/dev/utils/skills/skills/dispatch/scripts/closeout.py gate docket-1ph.10 --gate '<command>')`. Repeat `--gate` in order, one per command, no secrets. It runs in ~/dev/utils/docket-1ph.10-delivery. Report the exact command list and passing HEAD. If a gate fails, fix it and repeat at the new HEAD.
