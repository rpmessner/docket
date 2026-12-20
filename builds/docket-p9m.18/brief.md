# Brief: docket-p9m.18

## This build
- Ticket: docket-p9m.18
- Coordinator: Herdr terminal t2j6
- Worktree: ~/dev/utils/carryenv on feat/docket-p9m.18-carry-git-env
- Main checkout (ticket repo): ~/dev/utils/docket
- Build name (launch owner): carryenv
- Base: 793ad20291e89ba9098e58b966c2a83f140f1ef5
- Report: ~/dev/utils/docket/builds/docket-p9m.18/report.md
- Test-session model: openai-codex/gpt-6.2-sol

## Goal
The carry check's Git runs ignore the machine's system Git config and attributes, so a merge that conflicts under Git's defaults always leaves the approval stale. Exactly the ticket's How to check.


## Read first
- tickets/docket-p9m.18.md
- builds/docket-p9m.14/report.md and builds/docket-p9m.14/evidence/ (the fixture and the ready-to-apply test)
- crates/docket-core: GitGraph and the carry check (how it builds its Git environment today), crates/docket-core/tests/carry.rs
- docs/specs/merge-strategy.md decision 9
- AGENTS.md


## Tickets
docket-p9m.18

## Skills
- tdd
- verify-before-claiming


## Decisions already made
- First adapt the evidence test so Git reads the fixture as its system attributes inside the test sandbox, and see it fail with Carried. Then make it pass.
- Fix in one place: the environment every carry-check Git command runs with. Prefer Git's own switches (GIT_CONFIG_NOSYSTEM, GIT_ATTR_NOSYSTEM, an empty core.attributesFile) over parsing attributes.
- Keep the existing repository- and user-attribute isolation and every existing carry test passing.
- No #[ignore] tests (the text guard refuses them).


## Scope and boundaries
- Stay in this worktree and branch. Never push or open a pull request. Questions to the coordinator with hc send.
- The integration branch is `feat/docket-dnc.37.3-split-desk` (docket.toml work_branch), never main. When told the tip moved: `git fetch origin feat/docket-dnc.37.3-split-desk && git merge FETCH_HEAD`.


## Browser checks
None.


## Design
None: nothing a user sees changes.


## Done when
- Final gate, after merging the integration tip, from the main checkout's root (the command reads your branch and doesn't touch the main checkout's files; gate.sh takes a machine-wide slot itself): `cd ~/dev/utils/docket && timeout 3600 python3 ~/.agents/skills/dispatch/scripts/closeout.py gate docket-p9m.18 --gate 'nice -n 19 env CARGO_BUILD_JOBS=3 RUST_TEST_THREADS=3 scripts/gate.sh'`. Wrap long test runs in `timeout 600`.
- Report sent as `[docket-p9m.18 report] PATH`.
- After the final commit, record the listed gates for the paths you touched: `(cd "~/dev/utils/docket" && python3 ~/dev/utils/skills/skills/dispatch/scripts/closeout.py gate docket-p9m.18 --gate '<command>')`. Repeat `--gate` in order, one per command, no secrets. It runs in ~/dev/utils/carryenv. Report the exact command list and passing HEAD. If a gate fails, fix it and repeat at the new HEAD.
