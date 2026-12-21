# Brief: docket-xg4.29

## This build
- Ticket: docket-xg4.29
- Coordinator: Herdr terminal t5cg
- Worktree: ~/dev/utils/docket-xg4.29-footer-scope on feat/docket-xg4.29-footer-scope
- Main checkout (ticket repo): ~/dev/utils/docket
- Build name (launch owner): docket-xg4.29-footer-scope
- Base: 4b438090dfa7922a3cd327c71baa33ab37d7cbaa
- Report: ~/dev/utils/docket/builds/docket-xg4.29/report-r2.md
- Test-session model: openai-codex/gpt-6.2-sol

## Goal
The footer's numbers say what they count and its actions say what they do, as the owner picked in "Capacity together" (docket-q-ba6132e0ed038bd0): "7 running in all projects", "Limit for all projects: 10", the repo share as "docket: 2 of 3", "Global coordinator · Live" with the terminal address only in its tip, "Start epic coordinator" and "Start global coordinator", and "N stalled" as a button that opens List filtered to Stalled. At 658 the labels shorten, with the scope in the tip, and the stalled button, running, Limit and the repo share stay side by side.


## Read first
- `AGENTS.md`; `docket show docket-xg4.29` in `~/dev/utils/docket`.
- The approved spec: `git show spec/docket-xg4.21-footer:docs/specs/footer-scope.md` (local branch, commit 8c504139). Its acceptance checks are this build's checks. Bring the spec file onto your branch unchanged so it lands with the code.
- `docket question show docket-q-ba6132e0ed038bd0 --json`: the approved pictures for "Capacity together", change keys `all-projects-1198-dark`, `all-projects-658-light`, `epic-1198-dark`, `epic-658-light`, `global-tip-1198-dark`, `limit-tip-658-light`, `list-stalled-1198-dark`, `repo-1198-dark`, `repo-658-light`.
- The mockup round's prototype: local branch `archive/design/docket-xg4.29-footer-scope`, and `builds/docket-xg4.29/report.md` in the main checkout. A prototype: port what works, don't merge it.


## Tickets
docket-xg4.29

## Skills
- `tdd` at the footer's label seam: tests for the exact text at 1198 and 658 in the all-projects, epic and repo views; the terminal address appears only in the tip; pressing the stalled button opens List with the Stalled filter on; one row at 1198.
- `verify-before-claiming`.


## Decisions already made
- The words and the 658 order are settled by the pick. Anything that would read or sit differently from the approved pictures: stop and ask me with hc send.
- How capacity, limits, coordinator state and stalled are computed does not change, and neither do the limit menu's choices. The chip counts stalled tickets (the owner's earlier pick, docket-xg4.37.2, whose pull request #479 is open and conflicting): use the count the code has at your base and say in the report which it is.
- Two other footer tickets are approved and not started: docket-mrx will redesign the coordinator button so one control never means two things by selection, and docket-xg4.42 is about the Builds button being cut off under about 693 px. Don't solve either here; don't make either worse. If your labels make the footer overflow at 658, say so with a capture.
- Evidence: native captures in private headless Sway, made-up data, before at your base and after at your final head, for all nine change keys at the approved sizes and themes; crop to the footer and the tip, plus the List view for `list-stalled-1198-dark`. The owner has rejected pictures today for showing the right-hand panel's tab bars, so keep that panel out of the crops. Write `~/dev/utils/docket/builds/docket-xg4.29/evidence/manifest.json`, one row per change key (`change`, `before`, `after`; new screens say so), with new file names.


## Scope and boundaries
- The footer in `crates/docket-window` (capacity label, build-limit control, global and epic coordinator rows, stalled chip), the List filter hook for the stalled button, their tests, and `docs/specs/footer-scope.md`. No protected files: lint tables, `guard/`, `scripts/`, `clippy.toml`, `deny.toml`, `rustfmt.toml`, `crates/docket-platform/tests/boundary.rs`.
- Stay in this worktree and branch. Never push or open a pull request. Questions to the coordinator with hc send.
- Your base is `main` (4b438090), the work branch again; it does not yet contain today's merges (the Review desk among them). When I tell you main moved: `git fetch origin main && git merge FETCH_HEAD`, before the final capture and gate.
- Running sibling in the same file area: docket-c9s.2 adds a "Coordinator: stopped" state and a Resume popover to the footer's coordinator row. Keep your change to that row to its label text so the two merge cleanly. Others running: docket-e8q (macOS menus), docket-c9s.5 (Herdr reads), docket-7h9 (document reader).
- Never open, capture or drive the owner's window.


## Browser checks
None.


## Design
docket-xg4.29 docket-q-ba6132e0ed038bd0 8d4285ce6cd6363d2e50a1fbac9bba42443df7c07776a788017e4ad36b04c276 Capacity together


## Done when
- The spec's acceptance checks pass as tests, and the nine captures match the approved pictures; differences are listed under their own heading.
- Final gate, after merging main if I said it moved, from the main checkout's root (the command reads your branch and doesn't touch the main checkout's files; gate.sh takes a machine-wide slot itself): `cd ~/dev/utils/docket && timeout 3600 python3 ~/.agents/skills/dispatch/scripts/closeout.py gate docket-xg4.29 --gate 'nice -n 19 env CARGO_BUILD_JOBS=3 RUST_TEST_THREADS=3 scripts/gate.sh'`. Wrap long test runs in `timeout 600`. If it fails only on the pull-observation lock flake (docket-p9m.19.8), rerun once.
- Report sent as `[docket-xg4.29 report] PATH`, with a `Visual change:` line per change key and a `## Review notes` section.
- After the final commit, record the listed gates for the paths you touched: `(cd "~/dev/utils/docket" && python3 ~/dev/utils/skills/skills/dispatch/scripts/closeout.py gate docket-xg4.29 --gate '<command>')`. Repeat `--gate` in order, one per command, no secrets. It runs in ~/dev/utils/docket-xg4.29-footer-scope. Report the exact command list and passing HEAD. If a gate fails, fix it and repeat at the new HEAD.
