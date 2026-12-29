# Brief: docket-1ph.12

## This build
- Ticket: docket-1ph.12
- Coordinator: Herdr terminal t5cg
- Worktree: ~/dev/utils/docket-1ph.12-defect-pics on proto/docket-1ph.12-defect-pics
- Main checkout (ticket repo): ~/dev/utils/docket
- Build name (launch owner): docket-1ph.12-defect-pics
- Base: 29730edbf4c0191cd17c404208c147a63857b16d
- Report: ~/dev/utils/docket/builds/docket-1ph.12/report.md
- Test-session model: openai-codex/gpt-6.2-sol

## Goal
Design round for docket-1ph.12: pictures of a Go approval card on the Review desk for a ticket about a visual defect, showing the defect's picture inline, plus how such a ticket carries pictures. The owner picks before anything is built. No product change is published or merged from this round.


## Read first
- `AGENTS.md`; `docket show docket-1ph.12` in `~/dev/utils/docket` (both halves: filing pictures on a ticket, and the Go approval card).
- How question evidence is stored and shown today (`crates/docket-core/src/evidence.rs` `Source::for_repo`, `valid_local_path`; the question card's picture strip and viewer) and the Go approval card on the Review desk on `main`. docket-e7x.5 (a project setting to keep design pictures local) is building now: pictures for an unlinked project may live on the machine.


## Tickets
docket-1ph.12

## Skills
- `design-pack` for the named options; `prototype` on this throwaway branch; `ux-critique` on each option; `ui-patterns` for the "not attached" wording.
- `verify-before-claiming`.


## Decisions already made
- Show at least two clearly different options for the card (for example: a thumbnail strip under the title using the existing viewer; or one larger lead picture with a count for more).
- States, with made-up data: one picture; several pictures; no picture attached while the body names a path (flagged as not attached); a visual bug filed with no picture. At the Review desk's real sidebar width (dark) and at 658 light, plus `before.png` per state (today: no picture).
- In the report, propose the filing half: where a ticket's pictures live (public `pr-assets` for public projects, local for private or unlinked ones, the same rule as question evidence), the command shape to attach one, and whether filing a visual bug without a picture should refuse or warn, with your recommendation. Approve and Keep in Backlog do not change.
- Crop every picture tightly to the card, so options differ at a glance. At most 16 pictures in total.
- Native window captures in private headless Sway, made-up data, never the owner's window. Pictures go in `.pi/design/docket-1ph.12/<state>/<option>.png`. Send me the folder; I publish them. Don't push.


## Scope and boundaries
- A throwaway prototype; no tests required, nothing kept.
- Stay in this worktree and branch. Never push or open a pull request. Questions to the coordinator with hc send.
- Your base is `main` (29730edb). The machine is heavily loaded: prefix cargo with `nice -n 19 env CARGO_BUILD_JOBS=3`.
- Running siblings: docket-e7x.5 (local design pictures setting), docket-mrx (coordinator controls pictures round), docket-1ph.13, docket-jh1, docket-vra, docket-raf, docket-nwi.43, docket-e7x.6.


## Browser checks
None.


## Design
Design round: mockups only


## Done when
- No gate: a design round's branch is thrown away at retire and never published. Save each picture as `.pi/design/docket-1ph.12/<state-slug>/<option-slug>.png` (every picture a distinct file), send `[docket-1ph.12 images] <folder>` with one line per picture saying what differs, then write the report with what each option does in one sentence, the filing proposal, your `ux-critique` findings and recommendation.
- Report sent as `[docket-1ph.12 report] PATH`.
- After the final commit, record the listed gates for the paths you touched: `(cd "~/dev/utils/docket" && python3 ~/dev/utils/skills/skills/dispatch/scripts/closeout.py gate docket-1ph.12 --gate '<command>')`. Repeat `--gate` in order, one per command, no secrets. It runs in ~/dev/utils/docket-1ph.12-defect-pics. Report the exact command list and passing HEAD. If a gate fails, fix it and repeat at the new HEAD.
