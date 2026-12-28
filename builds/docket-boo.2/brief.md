# Brief: docket-boo.2

## This build
- Ticket: docket-boo.2
- Coordinator: Herdr terminal t805
- Worktree: ~/dev/utils/docket-worktrees/docket-boo.2-pr-state on feat/docket-boo.2-pr-state
- Main checkout (ticket repo): ~/dev/utils/docket
- Build name (launch owner): docket-boo.2-pr-state
- Base: 3b2a074c235abd938ca3ba306c6e18086bc645a3
- Report: ~/dev/utils/docket/builds/docket-boo.2/report.md
- Test-session model: openai-codex/gpt-6.2-sol

## Goal
docket-boo.2: the shared ticket state covers pull requests and the start order. Approved work stops saying "Review the pull request" and shows how long ago the owner approved it; On deck follows the order docket will really start things. Rows 7 to 11 of decision 3, and decisions 5, 8 and 14.


## Read first
- `AGENTS.md`; `docket show docket-boo.2` and `docket show docket-boo` in `~/dev/utils/docket`.
- Spec `docs/specs/home.md` (decision 3 rows 7 to 11; decisions 5, 8 and 14; acceptance checks 3 and 4) and design pack `docs/specs/home.design.md`.
- What docket-boo.1 shipped (merged in #634): the state function and the read-only command. Its report: `builds/docket-boo.1/report.md` in the main checkout. You build on that function; don't fork it.
- How `docket stalled` reads pull requests today, and how slots are ranked and granted (read-only).


## Tickets
docket-boo.2

## Skills
- `tdd` on the state function's case table, extended with rows 7 to 11 and each pair of neighbouring rows that can both match.
- Replay the four pull requests of 26 December from saved records: Stuck with "Approved 5 h ago" (check 3).
- An approved pull request that must merge after another ticket is Blocked by that ticket. A pull request that needs no approval counts its 2 hours from when it opened. An approval that no longer covers the head puts it back to waiting for the owner.
- On deck matches the order slots are then given, on a scratch setup (check 4).
- GitHub not answering: the last answer and its age, from a test double.
- `docket stalled --json` for tools is byte-identical to saved output; only what it prints for people changes.
- `verify-before-claiming`.


## Decisions already made
- A second copy for a "before" comparison is built outside the worktree (under `/var/tmp/<build name>/` or the build's scratch folder), never under its `.pi/`.
- Spec and design pack approved in docket-q-db6e47c0565b684f; breakdown in docket-q-0ef0f70a6ef8a409; layout B picked in docket-q-60d972c9905a2085. When they leave something open, ask with `hc send`.
- Read-only: no approvals, merges, slot records, holds or notices change.
- No view changes in this ticket.


## Scope and boundaries
- Stay in this worktree and branch; never push. Prefix cargo with `nice -n 19 env CARGO_BUILD_JOBS=3 RUST_TEST_THREADS=3`. Temp files under `/var/tmp`. Write files with the edit tool only. If a cargo build's sccache clients sit at zero CPU with no rustc child for 10 minutes, stop only your own command by PID and rerun it with `RUSTC_WRAPPER=` in its environment.
- Running siblings: docket-boo.3 (blocked-cause groups in the same state function: coordinate through small, separate additions, and name shared files in your report), docket-nwi.63, docket-nwi.64, docket-n0r.16, docket-n0r.8.
- Captures for the PR, if any, use made-up data in a private headless Sway, never the owner's real window.


## Browser checks
None.


## Design
None: nothing a user sees changes.


## Done when
- The tests above pass and were seen failing first.
- Final gate, recorded from the main checkout: `cd ~/dev/utils/docket && timeout 7500 python3 ~/.agents/skills/dispatch/scripts/closeout.py gate docket-boo.2 --gate-timeout 7200 --gate 'nice -n 19 env CARGO_BUILD_JOBS=3 RUST_TEST_THREADS=3 scripts/gate.sh'`.
- Report with the new states and their JSON, the 26 December replay, the On deck check, and `## Review notes`. Send `[docket-boo.2 report] PATH`.
- After the final commit, record the listed gates for the paths you touched: `(cd ~/dev/utils/docket && python3 ~/dev/utils/skills/skills/dispatch/scripts/closeout.py gate docket-boo.2 --gate '<command>')`. Repeat `--gate` in order, one per command, no secrets. It runs in ~/dev/utils/docket-worktrees/docket-boo.2-pr-state. Report the exact command list and passing HEAD. If a gate fails, fix it and repeat at the new HEAD.
