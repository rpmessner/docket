# Brief: docket-q9m.2

## This build
- Ticket: docket-q9m.2
- Coordinator: Herdr terminal t805
- Worktree: ~/dev/utils/docket-worktrees/docket-q9m.2-instructions on feat/docket-q9m.2-instructions
- Main checkout (ticket repo): ~/dev/utils/docket
- Build name (launch owner): docket-q9m.2-instructions
- Base: b5ff03021482e96b665b3a695fdb2765091e33ba
- Report: ~/dev/utils/docket/builds/docket-q9m.2/report.md
- Test-session model: google-ai-ultra/gemini-4-neon

## Goal
docket-q9m.2: ordinary instructions become a docket instruction kind, with outcome (seen, acting, paused, done), stop and resume, plus the pending list that go-state reads. Today `instruct.py` keeps them as `[instruction <id>] …` notes and parses them. The verbs and flags are listed in `docket contract --json` for the dotfiles guards.


## Read first
- `AGENTS.md`; `docket show docket-q9m.2` and `docket show docket-q9m` in `~/dev/utils/docket`.
- Today's rule: `~/dev/utils/skills/skills/dispatch/scripts/instruct.py`, the whole file (439 lines): note format, `instruction_groups`, `pending_instructions`, `pending_abandons`, `outcome`, `stop`, `binding_stops`, `release_resumed`, `check_stops`, and its tests. Real notes to read back: `docket show docket-e8q --json` (open instructions 71b28b12a74a and 237537029211) and `docket show sk-hcd --json` in `~/dev/utils/skills`.
- How go-state reads pending instructions: `~/dev/utils/skills/skills/dispatch/scripts/go-state.py` (`pending_instructions`).
- Docket's instruction code (`docket instruction abandon|list|outcome`) under `crates/docket-core/src/` and `crates/docket-cli/src/`, and the `docket contract --json` source.
- sk-hcd's plan: `docket show sk-hcd` in `~/dev/utils/skills`.


## Tickets
docket-q9m.2

## Skills
- `tdd` at the CLI seam and the core instruction model. The lifecycle is a state machine: declare it with `docket_fsm::machine!` (states, events, guards).
- Tests:
  - every note format instruct.py writes today reads back as an ordinary instruction with the same state;
  - outcome, stop and resume give the states and refusals instruct.py gives, including "after a stop, only an explicit resume";
  - the pending list matches `instruct.py`'s and go-state's for the same notes;
  - abandon still works unchanged;
  - `docket contract --json` lists the verbs.
- `code-review` (Risk axis: record format, replay of existing notes), `verify-before-claiming`.


## Decisions already made
- A second copy for a "before" comparison is built outside the worktree (under `/var/tmp/<build name>/` or the build's scratch folder), never under its `.pi/`.
- Existing notes are the history: read them back. Don't rewrite old notes. New records may be written in a new form only if the old notes still read back and instruct.py's reads keep working until skills switches (sk-ax0.2).
- Finding the instruction's terminal with Herdr (`terminal()` in instruct.py) stays in skills.
- Nothing calls this until skills switches; instruct.py stays as is.


## Scope and boundaries
- In: docket-core and docket-cli instruction code, the contract output, tests. Out: the window, instruct.py, Herdr.
- Stay in this worktree and branch; never push. Prefix cargo with `nice -n 19 env CARGO_BUILD_JOBS=3 RUST_TEST_THREADS=3`. Temp files under `/var/tmp`.
- Running siblings: docket-q9m.1 (question/step reuse; may touch the contract output too: keep your entries separate), docket-n0r.5 (window), docket-ivk, docket-std.


## Browser checks
None.


## Design
None: nothing a user sees changes.


## Done when
- The tests above pass.
- Final gates, run once from the main checkout's root: `cd ~/dev/utils/docket && timeout 7500 python3 ~/.agents/skills/dispatch/scripts/closeout.py gate docket-q9m.2 --gate-timeout 7200 --gate 'nice -n 19 env CARGO_BUILD_JOBS=3 RUST_TEST_THREADS=3 scripts/gate.sh'`.
- Report: what changed, test names, the contract entry, any instruct.py behavior docket could not match, commit SHAs, gate output. Send `[docket-q9m.2 report] PATH`.
- After the final commit, record the listed gates for the paths you touched: `(cd ~/dev/utils/docket && python3 ~/dev/utils/skills/skills/dispatch/scripts/closeout.py gate docket-q9m.2 --gate '<command>')`. Repeat `--gate` in order, one per command, no secrets. It runs in ~/dev/utils/docket-worktrees/docket-q9m.2-instructions. Report the exact command list and passing HEAD. If a gate fails, fix it and repeat at the new HEAD.
