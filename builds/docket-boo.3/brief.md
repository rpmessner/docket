# Brief: docket-boo.3

## This build
- Ticket: docket-boo.3
- Coordinator: Herdr terminal t805
- Worktree: ~/dev/utils/docket-worktrees/docket-boo.3-blocked-causes on feat/docket-boo.3-blocked-causes
- Main checkout (ticket repo): ~/dev/utils/docket
- Build name (launch owner): docket-boo.3-blocked-causes
- Base: 3b2a074c235abd938ca3ba306c6e18086bc645a3
- Report: ~/dev/utils/docket/builds/docket-boo.3/report.md
- Test-session model: openai-codex/gpt-6.2-sol

## Goal
docket-boo.3: group blocked tickets by the thing at the end of the chain, with how many tickets each one holds up, putting things waiting for the owner first. Decisions 16 to 20 of the Home spec.


## Read first
- `AGENTS.md`; `docket show docket-boo.3` and `docket show docket-boo` in `~/dev/utils/docket`.
- Spec `docs/specs/home.md` (decisions 16 to 20; acceptance check 2) and design pack `docs/specs/home.design.md`.
- What docket-boo.1 shipped (merged in #634): the state function and the read-only command. Its report: `builds/docket-boo.1/report.md` in the main checkout. Build on that function; don't fork it.
- How blockers, foreign blockers (`docket check`'s foreign_blockers), holds and maps are read today (read-only).


## Tickets
docket-boo.3

## Skills
- `tdd` on a pure cause-resolution function: from tickets and blockers to a list of causes, each with its kind, its own state, its project and the tickets it holds up.
- Every blocked ticket counts once, and Blocked equals the sum of its groups (check 2).
- Several blockers: the owner first, then the cause holding up most, then the lowest number.
- A cause in another project, in Backlog or not approved is named as such.
- A circle of tickets is one group, "Waiting for each other".
- A passed date says "Was due" and stays blocked.
- Planning that needs the owner is one group per map.
- `codebase-design` for where the resolver lives; `verify-before-claiming`.


## Decisions already made
- A second copy for a "before" comparison is built outside the worktree (under `/var/tmp/<build name>/` or the build's scratch folder), never under its `.pi/`.
- Spec and design pack approved in docket-q-db6e47c0565b684f; breakdown in docket-q-0ef0f70a6ef8a409; layout B picked in docket-q-60d972c9905a2085. When they leave something open, ask with `hc send`.
- Read-only: nothing is cleared or changed (holds, blockers).
- No view changes in this ticket.


## Scope and boundaries
- Stay in this worktree and branch; never push. Prefix cargo with `nice -n 19 env CARGO_BUILD_JOBS=3 RUST_TEST_THREADS=3`. Temp files under `/var/tmp`. Write files with the edit tool only. If a cargo build's sccache clients sit at zero CPU with no rustc child for 10 minutes, stop only your own command by PID and rerun it with `RUSTC_WRAPPER=` in its environment.
- Running siblings: docket-boo.2 (pull requests and start order in the same state function: keep your additions separate and name shared files in your report), docket-nwi.63, docket-nwi.64, docket-n0r.16, docket-n0r.8.


## Browser checks
None.


## Design
None: nothing a user sees changes.


## Done when
- The tests above pass and were seen failing first.
- A run for all projects whose groups add up to the blocked count, compared by hand with a few real tickets.
- Final gate, recorded from the main checkout: `cd ~/dev/utils/docket && timeout 7500 python3 ~/.agents/skills/dispatch/scripts/closeout.py gate docket-boo.3 --gate-timeout 7200 --gate 'nice -n 19 env CARGO_BUILD_JOBS=3 RUST_TEST_THREADS=3 scripts/gate.sh'`.
- Report with the causes' JSON shape, the all-projects run, and `## Review notes`. Send `[docket-boo.3 report] PATH`.
- After the final commit, record the listed gates for the paths you touched: `(cd ~/dev/utils/docket && python3 ~/dev/utils/skills/skills/dispatch/scripts/closeout.py gate docket-boo.3 --gate '<command>')`. Repeat `--gate` in order, one per command, no secrets. It runs in ~/dev/utils/docket-worktrees/docket-boo.3-blocked-causes. Report the exact command list and passing HEAD. If a gate fails, fix it and repeat at the new HEAD.
