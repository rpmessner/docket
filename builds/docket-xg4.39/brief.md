# Brief: docket-xg4.39

## This build
- Ticket: docket-xg4.39
- Coordinator: Herdr terminal t5cg
- Worktree: ~/dev/utils/docket-xg4.39-offline-icon on proto/docket-xg4.39-offline-icon
- Main checkout (ticket repo): ~/dev/utils/docket
- Build name (launch owner): docket-xg4.39-offline-icon
- Base: 29730edbf4c0191cd17c404208c147a63857b16d
- Report: ~/dev/utils/docket/builds/docket-xg4.39/report.md
- Test-session model: openai-codex/gpt-6.2-sol

## Goal
Design round for docket-xg4.39: pictures of an offline machine's tab showing a small icon with "Unreachable" in a hover tooltip, instead of the always-visible word that overflows the 240 px tab strip. The owner picks before anything is built. No product change is published or merged from this round.


## Read first
- `AGENTS.md`; `docket show docket-xg4.39` in `~/dev/utils/docket`.
- The Machines tabs in `crates/docket-window/src/` on `main`.


## Tickets
docket-xg4.39

## Skills
- `design-pack` for the named options; `prototype` on this throwaway branch; `ux-critique` on each option.
- `verify-before-claiming`.


## Decisions already made
- An earlier round (2026-12-20) left a prototype on branch at `fb2420a3` (worktree `~/dev/utils/offlineicon`, 16 pictures in its `.pi/design/`, "two offline machine tab icons"). It ended without a report. Read it and reuse what fits (you may cherry-pick its prototype commit). Do not edit that old worktree.
- Show at least two clearly different icon options (shape or placement on the tab). The accessible label stays '{name} Unreachable'. Reachable tabs and how reachability is decided do not change.
- States, with made-up data: one offline machine; several offline machines; the tooltip shown. At 1198 dark and 658 light, plus `before.png` per state (today: the word overflows).
- Crop every picture tightly to the tab strip, so options differ at a glance. At most 16 pictures in total.
- Native window captures in private headless Sway, made-up data, never the owner's window. Pictures go in `.pi/design/docket-xg4.39/<state>/<option>.png`. Send me the folder; I publish them. Don't push.


## Scope and boundaries
- A throwaway prototype; no tests required, nothing kept.
- Stay in this worktree and branch. Never push or open a pull request. Questions to the coordinator with hc send.
- Your base is `main` (29730edb). The machine is heavily loaded: prefix cargo with `nice -n 19 env CARGO_BUILD_JOBS=3`.
- Running siblings: docket-1ph.12 and docket-mrx (pictures rounds), docket-1ph.13, docket-jh1, docket-raf, docket-nwi.43, docket-e7x.6.


## Browser checks
None.


## Design
Design round: mockups only


## Done when
- No gate: a design round's branch is thrown away at retire and never published. Save each picture as `.pi/design/docket-xg4.39/<state-slug>/<option-slug>.png` (every picture a distinct file), send `[docket-xg4.39 images] <folder>` with one line per picture saying what differs, then write the report with what each option does in one sentence, your `ux-critique` findings and recommendation.
- Report sent as `[docket-xg4.39 report] PATH`.
- After the final commit, record the listed gates for the paths you touched: `(cd "~/dev/utils/docket" && python3 ~/dev/utils/skills/skills/dispatch/scripts/closeout.py gate docket-xg4.39 --gate '<command>')`. Repeat `--gate` in order, one per command, no secrets. It runs in ~/dev/utils/docket-xg4.39-offline-icon. Report the exact command list and passing HEAD. If a gate fails, fix it and repeat at the new HEAD.
