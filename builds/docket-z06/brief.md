# Brief: docket-z06

## This build
- Ticket: docket-z06
- Coordinator: Herdr terminal t805
- Worktree: ~/dev/utils/docket-worktrees/docket-z06-script-contract on feat/docket-z06-script-contract
- Main checkout (ticket repo): ~/dev/utils/docket
- Build name (launch owner): docket-z06-script-contract
- Base: 02e88714d4faddf3f32f05234f6a55849075099d
- Report: ~/dev/utils/docket/builds/docket-z06/report.md
- Test-session model: openai-codex/gpt-6.2-sol

## Goal
docket-z06: build scripts get a stable answer from docket, refusals included. With `--json`, a refusal carries a short fixed code and the message, and the consumer contract lists every command, argument, field and refusal code the callers rely on. A docket test fails when a promised item disappears.


## Read first
- `AGENTS.md`; `docket show docket-z06` in `~/dev/utils/docket` (its checklist is the acceptance list).
- `docket contract` and its source and tests; the README's contract rollout rules.
- The callers, which are the source of truth for the list: `~/dev/utils/skills/skills/dispatch/scripts/*.py` (launch, closeout, go-state, ask, instruct, loop_record, sync-main, ready-repos), the guard hooks in `~/dev/dotfiles/agents/claude-hooks/` (for example `role_commands.py`) and `~/dev/utils/skills/pi/house-guard/index.ts`, and foreman's calls in `~/dev/utils/foreman`. Grep for every `docket` invocation and the fields and texts it parses.
- sk-xr6.122 in skills, which compares a refusal sentence word for word today.


## Tickets
docket-z06

## Skills
- `tdd` at the CLI: a refusal with `--json` prints the code and the message. Codes separate nothing to do, not allowed, wrong arguments and docket failed. Exit codes and plain text stay as they are.
- A contract test fails when a listed command, field or code is removed. Show it failing on a planted removal.
- `codebase-design` for where codes live (one table, not strings scattered through commands); `verify-before-claiming`.


## Decisions already made
- A second copy for a "before" comparison is built outside the worktree (under `/var/tmp/<build name>/` or the build's scratch folder), never under its `.pi/`.
- Only what callers use is promised; everything else stays free to change.
- Existing text and exit codes keep working until the launcher and guard hooks declare the new contract version (README rollout rules). No script changes in this ticket; report what each caller should switch to.
- Docket reads no Herdr state for this.


## Scope and boundaries
- Stay in this worktree and branch; never push. Prefix cargo with `nice -n 19 env CARGO_BUILD_JOBS=3 RUST_TEST_THREADS=3`. Temp files under `/var/tmp`. Create new files with the write tool, then change them with the edit tool. If a cargo build's sccache clients sit at zero CPU with no rustc child for 10 minutes, stop only your own command by PID and rerun it with `RUSTC_WRAPPER=` in its environment.
- Read the skills, dotfiles and foreman files; don't edit them.
- Running siblings: docket-nwi.67 (new slot notice verb, held), docket-nwi.68 and docket-n0r.18 (publishing), docket-euh.1, docket-n0r.7, docket-n0r.9, docket-n0r.10. Expect merge rounds in CLI files; keep the change to output shape, not behaviour.
- This touches the merge and question commands' refusals, so run the verify-merge checks.


## Browser checks
None.


## Design
None: nothing a user sees changes.


## Done when
- The tests above pass and were seen failing first.
- The report lists each caller, the commands it uses, and the codes it should switch to.
- Final gates, recorded from the main checkout, in this order:
  `cd ~/dev/utils/docket && timeout 7500 python3 ~/.agents/skills/dispatch/scripts/closeout.py gate docket-z06 --gate-timeout 7200 --gate 'nice -n 19 env CARGO_BUILD_JOBS=3 RUST_TEST_THREADS=3 scripts/gate.sh' --gate 'python3 -B -m unittest discover -s .agents/skills/verify-merge' --gate 'nice -n 19 env CARGO_BUILD_JOBS=3 RUST_TEST_THREADS=3 python3 .agents/skills/verify-merge/verify-merge.py "$HOME/dev/dotfiles/agents/claude-hooks" "$HOME/dev/utils/skills/pi/house-guard/index.ts"'`
- Report with `## Review notes`. Send `[docket-z06 report] PATH`.
- After the final commit, record the listed gates for the paths you touched: `(cd ~/dev/utils/docket && python3 ~/dev/utils/skills/skills/dispatch/scripts/closeout.py gate docket-z06 --gate '<command>')`. Repeat `--gate` in order, one per command, no secrets. It runs in ~/dev/utils/docket-worktrees/docket-z06-script-contract. Report the exact command list and passing HEAD. If a gate fails, fix it and repeat at the new HEAD.
