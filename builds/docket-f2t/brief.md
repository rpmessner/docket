# Brief: docket-f2t

## This build
- Ticket: docket-f2t
- Coordinator: Herdr terminal t2j6
- Worktree: ~/dev/utils/adopt on feat/docket-f2t-registry-adopt
- Main checkout (ticket repo): ~/dev/utils/docket
- Build name (launch owner): adopt
- Base: 4693bad7efdc9ee4b565583aa5f06f3c77869b36
- Report: ~/dev/utils/docket/builds/docket-f2t/report.md
- Test-session model: openai-codex/gpt-6.2-sol

## Goal
Add 'docket registry adopt': copy foreman's projects.toml (and projects.local.toml if present) into docket's registry folder, never overwriting, and say what it copied. Exactly the ticket's How to check.


## Read first
- tickets/docket-f2t.md
- crates/docket-core/src/config.rs (legacy_registry_dir, the foreman notice, registry paths) and docket_platform::registry_dir
- crates/docket-cli: the existing registry or projects subcommands, help text conventions
- AGENTS.md


## Tickets
docket-f2t

## Skills
- tdd
- verify-before-claiming


## Decisions already made
- One subcommand under the existing registry command group if there is one, else 'docket registry adopt'; follow the CLI's help and JSON conventions.
- Read foreman's files only; never change or delete them. Never overwrite docket's files; say which were skipped.
- Output names each file copied or skipped by file name, never its contents.
- docket-m5x will delete legacy_registry_dir: give adopt its own small path lookup for foreman's folder so it survives that, and say so in the report.
- Tests: both present, only shared, neither, docket's already present, second run.


## Scope and boundaries
- Stay in this worktree and branch. Never push or open a pull request. Questions to the coordinator with hc send.
- The integration branch is `feat/docket-dnc.37.3-split-desk` (docket.toml work_branch), never main. When told the tip moved: `git fetch origin feat/docket-dnc.37.3-split-desk && git merge FETCH_HEAD`.


## Browser checks
None.


## Design
None: nothing a user sees changes.


## Done when
- Final gate, after merging the integration tip, from the main checkout's root (the command reads your branch and doesn't touch the main checkout's files; gate.sh takes a machine-wide slot itself): `cd ~/dev/utils/docket && timeout 3600 python3 ~/.agents/skills/dispatch/scripts/closeout.py gate docket-f2t --gate 'nice -n 19 env CARGO_BUILD_JOBS=3 RUST_TEST_THREADS=3 scripts/gate.sh'`. Wrap long test runs in `timeout 600`.
- Report sent as `[docket-f2t report] PATH`.
- After the final commit, record the listed gates for the paths you touched: `(cd "~/dev/utils/docket" && python3 ~/dev/utils/skills/skills/dispatch/scripts/closeout.py gate docket-f2t --gate '<command>')`. Repeat `--gate` in order, one per command, no secrets. It runs in ~/dev/utils/adopt. Report the exact command list and passing HEAD. If a gate fails, fix it and repeat at the new HEAD.
