# Brief: docket-nwi.34

## This build
- Ticket: docket-nwi.34
- Coordinator: Herdr terminal t5cg
- Worktree: ~/dev/utils/docket-worktrees/docket-nwi.34-lapsed-grants on feat/docket-nwi.34-lapsed-grants
- Main checkout (ticket repo): ~/dev/utils/docket
- Build name (launch owner): docket-nwi.34-lapsed-grants
- Base: 7db0b7b17d5e899adfb210d94a813d7c285d6ae9
- Report: ~/dev/utils/docket/builds/docket-nwi.34/report-r4.md
- Test-session model: openai-codex/gpt-6.2-sol

## Goal
When a slot grant runs out unused, the owner sees it. The ticket shows as stalled, "Grant ran out unused · N times". The project shows a warning under the capacity line, "<project> · N grants ran out unused", with the launcher's refusal reason when there is one, and a Stalled mark on its project tab. `docket stalled --json` carries the same facts. Today the queue looks healthy while grants lapse; on the Mac, 8 ran out unseen.


## This round
Recapture only. Your accepted build is reviewed. Publish refuses its pictures because main has moved, and main's code changes can change what the window looks like. The final comparison must be taken at current main and at your merged head. Don't change code.

1. Merge main: `git -C ~/dev/utils/docket-worktrees/docket-nwi.34-lapsed-grants merge --no-ff -m "chore(docket-nwi.34): merge main into feat/docket-nwi.34-lapsed-grants" origin/main`. Use exactly that title, because publish's review check rejects any other. If the merge conflicts, stop and send t5cg the conflicting paths.
2. Recapture every change key in `~/dev/utils/docket/builds/docket-nwi.34/evidence/manifest.json`, with the same made-up data, sizes, themes and crops as your accepted pictures and the same capture script. Take Before at `origin/main` (the commit you just merged) and After at your new HEAD. Use private headless Sway only, never the owner's window.
3. Compare each new After with your previously accepted After using `magick compare -metric AE`. Under its own heading, explain every differing pixel and say whether main's changes caused it. If an After differs in a way the owner's pick didn't show, stop and report before going further.
4. Overwrite the manifest and the PNGs in `~/dev/utils/docket/builds/docket-nwi.34/evidence/` (same file names).
5. Write the round report with one line `Captured: <origin/main full sha> <new HEAD full sha>` and the AE table. Send `[docket-nwi.34 report] PATH` to t5cg. Don't run the gate (publish runs it), and don't push.

Prefix any cargo with `nice -n 19 env CARGO_BUILD_JOBS=3 RUST_TEST_THREADS=3`.

## Read first
- `AGENTS.md`; `docket show docket-nwi.34` in `~/dev/utils/docket`, including the incident in Details.
- The design round: `builds/docket-nwi.34/report.md` and the picked option's pictures in `docket question show docket-q-fe5dd675cfe2c5a1 --json` (`design_options["Ticket and project"]`). Match them.
- What docket already records on a lapse: it frees the slot, returns the job to the line and pauses new grants to the project until the next capacity read. Also read `docket slot launch-failed`. Both are in `crates/docket-core/src/slots/` (reading.rs, the wait history).
- Where stalls show today: `crates/docket-window/src/display_state.rs` (`Stall`), the Board's Stalled lane, the footer's Stalled button and List filter, the capacity readout and project tabs; `docs/specs/status-vocabulary.md`.
- `docket stalled` in `crates/docket-cli/src/stalled.rs`. It gained `slot_waits` in docket-nwi.41 (being published as of 2026-12-22; it may be on main when you start). Keep it compatible.


## Tickets
docket-nwi.34

## Skills
- `tdd` at these seams:
  - Core: counting lapsed grants per ticket and per project since the project's last start, from the wait history.
  - Core: `slot launch-failed` storing an optional reason.
  - CLI: `docket stalled --json` lists a lapsed ticket with its reason and count.
  - Window: display-state tests that a lapsed ticket shows `Grant ran out unused · N times`, and that a project whose grant started in time is unchanged.
- `verify-collisions` (you touch slot reading and launch-failed): run its script and keep its properties.
- `verify-before-claiming`; `ui-patterns` for the wording.


## Decisions already made
- The owner picked **Ticket and project** (docket-q-fe5dd675cfe2c5a1).
  - Ticket: Stalled lane reason, footer Stalled count and Stalled List row.
  - Project: a warning under the capacity line, plus a Stalled mark on the project tab.
  - The healthy project shows none of this.
- `docket slot launch-failed` gains an optional reason (additive; existing calls without one keep working). The warning shows "launcher refused: <reason>" only when a reason was recorded. The skills-side launcher passing the reason is a separate change; do not edit the skills repo.
- The lapse count resets when the project next starts a build. What docket does on a lapse (free, requeue, pause) does not change.
- No new tab bar or panel.
- In the report, give the exact `launcher_fields` lines to add for any new `docket stalled --json` field.


## Scope and boundaries
- `crates/docket-core/src/slots/`, `crates/docket-cli` (stalled, slot launch-failed), `crates/docket-window` display and views, and their tests. No protected files: lint tables, `guard/`, `scripts/`, `clippy.toml`, `deny.toml`, `rustfmt.toml`, `crates/docket-platform/tests/boundary.rs`. Stop and ask if one seems needed.
- Stay in this worktree and branch. Never push or open a pull request. Questions to the coordinator with hc send.
- The machine is loaded and the owner is using it: prefix cargo with `nice -n 19 env CARGO_BUILD_JOBS=3 RUST_TEST_THREADS=3`.
- Running siblings in slot code:
  - docket-nwi.33 (lapsed launches redeem grants before launch).
  - docket-nwi.37 (requeue stopped builds).
  - docket-nwi.41 (stalled `slot_waits`, publishing).

  Merge `origin/main` before your final gate. Others: docket-e7x.4 (Mac updater), docket-1ph.4 (phone inbox, publishing), docket-e8q (Mac menus, publishing).


## Browser checks
None.


## Design
docket-nwi.34 docket-q-fe5dd675cfe2c5a1 e647921f20548c2be034d9c31c3d093184a2ef61488f1b67802095d8fefebe42 Ticket and project

## Done when
- The new tests pass and failed before the change.
- Before/after captures for every picked change: board, stalled-list, capacity and project-row, each at 1198 dark and 658 light. Take them in a private headless Sway with made-up data (project Harbor with 3 lapsed grants and no launch; Kiln healthy with a running build), never the owner's window, and crop tightly to the part that changes. Write `builds/docket-nwi.34/evidence/manifest.json` per the `pr` skill, with change keys `docket-nwi.34/<change>`.
- Final gates from the main checkout's root, in order: `cd ~/dev/utils/docket && timeout 7500 python3 ~/.agents/skills/dispatch/scripts/closeout.py gate docket-nwi.34 --gate-timeout 7200 --gate 'env CARGO_BUILD_JOBS=3 RUST_TEST_THREADS=3 timeout 900 bash .agents/skills/verify-collisions/verify-collisions.sh' --gate 'nice -n 19 env CARGO_BUILD_JOBS=3 RUST_TEST_THREADS=3 scripts/gate.sh'`.
- Report sent as `[docket-nwi.34 report] PATH`, with a `## Review notes` section.
- After the final commit, record the listed gates for the paths you touched: `(cd "~/dev/utils/docket" && python3 ~/dev/utils/skills/skills/dispatch/scripts/closeout.py gate docket-nwi.34 --gate '<command>')`. Repeat `--gate` in order, one per command, no secrets. It runs in ~/dev/utils/docket-worktrees/docket-nwi.34-lapsed-grants. Report the exact command list and passing HEAD. If a gate fails, fix it and repeat at the new HEAD.
