# Brief: docket-n0r.1

## This build
- Ticket: docket-n0r.1
- Coordinator: Herdr terminal t805
- Worktree: ~/dev/utils/docket-worktrees/docket-n0r.1-rules-answer on feat/docket-n0r.1-rules-answer
- Main checkout (ticket repo): ~/dev/utils/docket
- Build name (launch owner): docket-n0r.1-rules-answer
- Base: 6c568240167ed8de076623cb62fa8b343fee209b
- Report: ~/dev/utils/docket/builds/docket-n0r.1/report.md
- Test-session model: google-ai-ultra/gemini-4-neon

## Goal
Docket works out what applies to a ticket or pull request in one place: given a project, a ticket and optionally a pull request, one function returns each stage and approval that applies, with the rule that decided it, as data. A command gives that answer. Every answer matches today's: nothing changes for any project.


## Read first
- `AGENTS.md`; `docket show docket-n0r.1` and `docket show docket-n0r` in `~/dev/utils/docket`.
- Spec `docs/specs/project-settings.md` (decisions 4, 8, 10, 44, 45, 46) and design pack `docs/specs/project-settings.design.md`. Both are owner-approved; follow them.
- Today's merge rules: where `docket pull show --json` decides `approved`, `records_only`, `type_personal`, `type_prototyping` and `approval_carried`, and where project types decide which stages a ticket goes through (visual and non-visual).
- `crates/docket-core/src/consumer_contract.json`: if the new command's output is something other tools read, it joins the contract; name that in the report.


## Tickets
docket-n0r.1

## Skills
- First, before any change: save the baseline from today's code. Verdicts for the saved set of recorded pull requests, and the stages a visual and a non-visual ticket go through, for every tracked project. Commit it as a test fixture.
- `tdd` at the new function (decision 45): a table of settings, ticket and pull request against the expected answer, covering every setting. The three templates give the same answers as today's three types.
- A fact that does not exist yet at a stage is not "can't tell"; a file that can't be read counts as a match (tested).
- The baseline comparison test: every saved answer still matches after the rules move behind the function.
- `codebase-design` for where the seam goes; `verify-before-claiming` before the report.


## Decisions already made
- A second copy for a "before" comparison is built outside the worktree (under `/var/tmp/<build name>/` or the build's scratch folder), never under its `.pi/`.
- Behaviour must not change: this ticket only moves today's rules behind one function and adds the command. No settings files are read or written yet (later n0r tickets).
- The merge verdict keeps its current reasons. `settings_allowed` (agreed with the dotfiles guard) is added by docket-n0r.2, not here.
- If the spec and today's code disagree on a current answer, today's code wins for this ticket; list each such case in the report.


## Scope and boundaries
In: docket-core's merge and stage rules, a new rules module, the new command in docket-cli, their tests and fixtures.
Out: the window's look, skills repo scripts, settings files, the guards, the runner.
Running siblings: none building. PRs #600 (docket-ism, top bar) and #601 (docket-nwi.62, pickup) are open; don't touch their files beyond what the move requires. Prefix cargo with `nice -n 19 env CARGO_BUILD_JOBS=3 RUST_TEST_THREADS=3`.


## Browser checks
None.


## Design
None: nothing a user sees changes.


## Done when
- The baseline fixture is committed before the change, and the comparison and table tests pass.
- Final gates, run once from the main checkout's root: `cd ~/dev/utils/docket && timeout 7500 python3 ~/.agents/skills/dispatch/scripts/closeout.py gate docket-n0r.1 --gate-timeout 7200 --gate 'nice -n 19 env CARGO_BUILD_JOBS=3 RUST_TEST_THREADS=3 scripts/gate.sh'`.
- Report with the function's signature and answer shape, the command and an example output, whether the contract changed, any spec-versus-code differences, test names, and `## Review notes`. Send `[docket-n0r.1 report] PATH` to the coordinator. Don't push.
- After the final commit, record the listed gates for the paths you touched: `(cd ~/dev/utils/docket && python3 ~/dev/utils/skills/skills/dispatch/scripts/closeout.py gate docket-n0r.1 --gate '<command>')`. Repeat `--gate` in order, one per command, no secrets. It runs in ~/dev/utils/docket-worktrees/docket-n0r.1-rules-answer. Report the exact command list and passing HEAD. If a gate fails, fix it and repeat at the new HEAD.
