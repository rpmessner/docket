# Brief: docket-5qz

## This build
- Ticket: docket-5qz
- Coordinator: Herdr terminal t805
- Worktree: ~/dev/utils/docket-worktrees/docket-5qz-ticket-branch on docs/docket-5qz-ticket-branch
- Main checkout (ticket repo): ~/dev/utils/docket
- Build name (launch owner): docket-5qz-ticket-branch
- Base: 692fe0ddac0da055e95d65f0aa9a1d81a74f5ecd
- Report: ~/dev/utils/docket/builds/docket-5qz/report.md
- Test-session model: google-ai-ultra/gemini-4-neon

## Goal
A written recommendation, backed by a small trial, on whether tickets should move to their own branch that docket commits to and syncs by itself. The owner decides; nothing real moves in this ticket.


## Read first
- `AGENTS.md`; `docket show docket-5qz`, the question `docket question show docket-q-491c792d846b3215`, and `docket show docket-n0r.9` in `~/dev/utils/docket`.
- How tickets are read and written today: docket-core's ticket store, `docket doc path`, the records pull request flow (`~/dev/utils/skills/skills/dispatch/closeout.md` → records, `closeout.py records`), `records_merge` in `docs/specs/pull-approval.md`, and `sync-main.py`.
- Who reads ticket files as plain files: the guards (`~/dev/dotfiles/agents/claude-hooks`, `block-file-write.py`), dispatch scripts, worktrees made by `launch.py`, the window.
- `research` skill for the note; `design-pack` only if a diagram makes the options clearer.


## Tickets
docket-5qz

## Skills
- The trial is a scratch repository under your worktree's scratch area (or `$TMPDIR`), never a real repository: two checkouts, a ticket branch, edit a ticket in one, see it arrive in the other without a pull request. Include the trial script so the owner can rerun it, and its output.
- Answer every question in the ticket's Details, including a fair case for keeping today's layout.
- `verify-before-claiming` for every claim about today's behaviour: cite the file or command.


## Decisions already made
- A second copy for a "before" comparison is built outside the worktree (under `/var/tmp/<build name>/` or the build's scratch folder), never under its `.pi/`.
- No change to any real repository, ticket, hook or script.
- Owner decisions stay where they are (outside the tracked files).
- Write the recommendation as a document the owner can decide from: options, what each breaks, how to go back, cost, and your pick with reasons.


## Scope and boundaries
In: a note via `docket doc path note research <slug>` (the commit hook refuses other layouts), the trial script and its output, on your branch.
Out: code, hooks, skills, real tickets.
Running siblings: docket-s24.1, s24.2 and s24.3 (window GitHub reads). No shared files.


## Browser checks
None.


## Design
None: nothing a user sees changes.


## Done when
- The note answers every Details question, compares the options fairly and gives a recommendation; the trial script runs and its output is in the note.
- Final gates, run once from the main checkout's root: `cd ~/dev/utils/docket && timeout 7500 python3 ~/.agents/skills/dispatch/scripts/closeout.py gate docket-5qz --gate-timeout 7200 --gate 'nice -n 19 env CARGO_BUILD_JOBS=3 RUST_TEST_THREADS=3 scripts/gate.sh'`.
- Report with the recommendation in one paragraph, how to rerun the trial, and `## Review notes`. Send `[docket-5qz report] PATH` to the coordinator. Don't push.
- After the final commit, record the listed gates for the paths you touched: `(cd ~/dev/utils/docket && python3 ~/dev/utils/skills/skills/dispatch/scripts/closeout.py gate docket-5qz --gate '<command>')`. Repeat `--gate` in order, one per command, no secrets. It runs in ~/dev/utils/docket-worktrees/docket-5qz-ticket-branch. Report the exact command list and passing HEAD. If a gate fails, fix it and repeat at the new HEAD.
