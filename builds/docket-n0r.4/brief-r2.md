# Brief: docket-n0r.4

## This build
- Ticket: docket-n0r.4
- Coordinator: Herdr terminal t805
- Worktree: ~/dev/utils/docket-worktrees/docket-n0r.4-go-settings on feat/docket-n0r.4-go-settings
- Main checkout (ticket repo): ~/dev/utils/docket
- Build name (launch owner): docket-n0r.4-go-settings
- Base: ff3339fb019f02d9e533e674e30bc3acde009d84
- Report: ~/dev/utils/docket/builds/docket-n0r.4/report-r2.md
- Test-session model: google-ai-ultra/gemini-4-neon

## Goal
A project that follows settings chooses what needs the owner's Go: every ticket, epics that cover their tickets (today's behaviour), or everything except small bugs and chores. A ticket that starts alone is recorded as started by settings, never as the owner's Go. Projects without the follows marker behave exactly as today.


## This round
Review of report.md at 4f89125e: the readiness table and tests are right. Four things before publish:

1. **No window change.** The brief's Design is "None: nothing a user sees changes", but the window now has a "Started by settings" label with Approve and Move choices. Remove that: for `Approval::Settings`, render exactly what the window shows today for a ticket with no Go (no new label, no new controls), and leave a comment pointing at docket-n0r.5, which owns the screen. Keep the match exhaustive.
2. **`approved_by` must not name the ticket.** In `remote.rs` (~254) and `remote/tickets.rs` (~174) `go_source(..).id` names the ticket itself for a settings start. A settings start must never read as anyone's Go: give it no `approved_by` (or an explicit settings value, if the field's type has one), and test it.
3. **The started-alone marker must be guarded.** `started-alone/<project>/<id>` sits outside the guard's `settings` paths, so an agent could write one and keep a relabelled task going as "started by settings". Move it under a path listed in `docket guard paths --json` → `settings` (the rule copies' parent or the settings folder), and test that a marker for a ticket that was never ready by settings doesn't make it ready or keep it going.
4. **Owner Go after a settings start, through the remote batch path.** Exercise `mark_go` through the remote batch path on a settings-started ticket: the owner's Go is recorded and wins, and nothing refuses it as "already marked".

Leave `follows_settings: false` and the contract warnings alone. I'll tell the skills coordinator about `started_by` for go-state and the slot ranker.


## Read first
- `AGENTS.md`; `docket show docket-n0r.4` and `docket show docket-n0r` in `~/dev/utils/docket`.
- Spec `docs/specs/project-settings.md` decisions 6 (starting work) and 11; design pack `docs/specs/project-settings.design.md`. Owner-approved.
- docket-n0r.3 (merged in #613): the `follows` marker (`settings::Store::follows()`), rule copies and the stricter-of-two rule sets; `rules::answer` (#602); the `go` setting in `docket settings show --json`.
- How Go and readiness work today: `docket ready --go --json` (`go`, `go_from`, `pickup`), and where epic Go is inherited.


## Tickets
docket-n0r.4

## Skills
- `tdd` at the readiness answer: a table of setting (every ticket / epics / bugs and chores alone) × ticket type and Visual change × parent Go → ready or waits, and why.
- "Every ticket" stops a child inheriting its epic's Go. A visual bug or chore always waits. A ticket that started alone carries a record that settings started it, distinct from the owner's Go, in JSON and in history.
- A ticket's type is fixed once its build starts (decision 41 style): a later relabel to chore does not start it.
- `verify-before-claiming`.


## Decisions already made
- A second copy for a "before" comparison is built outside the worktree (under `/var/tmp/<build name>/` or the build's scratch folder), never under its `.pi/`.
- Projects without the marker keep today's behaviour exactly.
- Never write the owner's Go mark from settings.
- Agents still cannot set Go (owner commands stay owner-only).


## Scope and boundaries
In: docket-core readiness and Go, the ready JSON, tests.
Out: the window's screen (docket-n0r.5), merges (done in n0r.3), skills scripts. If the skills' go-state or the slot ranker must read the new record, report it rather than editing skills.
Running siblings: docket-n0r.11 (pull request line count, pulls code), docket-n0r.5 (settings screen design round). Prefix cargo with `nice -n 19 env CARGO_BUILD_JOBS=3 RUST_TEST_THREADS=3`.
Never set a real project to follow settings; use scratch projects under a temporary HOME with temporary `XDG_DATA_HOME` and `XDG_CONFIG_HOME`.


## Browser checks
None.


## Design
None: nothing a user sees changes.

## Done when
- The four changes have passing tests, and the gate passes at the new head, run once from the main checkout's root: `cd ~/dev/utils/docket && timeout 7500 python3 ~/.agents/skills/dispatch/scripts/closeout.py gate docket-n0r.4 --gate-timeout 7200 --gate 'nice -n 19 env CARGO_BUILD_JOBS=3 RUST_TEST_THREADS=3 scripts/gate.sh'`.
- Write report-r2.md with what changed per item, test names, the marker's new path and the gate output; send `[docket-n0r.4 report] PATH`. Don't push.
- After the final commit, record the listed gates for the paths you touched: `(cd ~/dev/utils/docket && python3 ~/dev/utils/skills/skills/dispatch/scripts/closeout.py gate docket-n0r.4 --gate '<command>')`. Repeat `--gate` in order, one per command, no secrets. It runs in ~/dev/utils/docket-worktrees/docket-n0r.4-go-settings. Report the exact command list and passing HEAD. If a gate fails, fix it and repeat at the new HEAD.
