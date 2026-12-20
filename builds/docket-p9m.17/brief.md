# Brief: docket-p9m.17

## This build
- Ticket: docket-p9m.17
- Coordinator: Herdr terminal t2j6
- Worktree: ~/dev/utils/epicclose on fix/docket-p9m.17-epic-close-target
- Main checkout (ticket repo): ~/dev/utils/docket
- Build name (launch owner): epicclose
- Base: 9d4c274f6ca2c06c0f2a86c626ce7ad56c5a7cfc
- Report: ~/dev/utils/docket/builds/docket-p9m.17/report.md
- Test-session model: openai-codex/gpt-6.2-sol

## Goal
Fix docket-p9m.17: with work_branch configured, a pull request whose head is that work branch and whose base is the default branch is a valid merge target (it reads owner_approved once the owner approves), while every other pull request into the default branch keeps today's rule (wrong_target, records-only aside) and a work branch into a release branch still reads release_branch.


## Read first
- `AGENTS.md`; `docket show docket-p9m.17`; `docs/specs/merge-strategy.md` (the Closing paragraph) in `~/dev/utils/docket`. The verdict's target rule lives in the pull verdict code under `crates/docket-core/src/pull/`; p9m.11's warnings and its tests show the fixtures.


## Tickets
docket-p9m.17

## Skills
- `tdd`: the three fixture cases from the ticket, failing on the tip for B -> main.
- `verify-merge`: this changes the merge verdict, so run its unit tests and the full check, and update its projection if the target rule is modelled there.
- `code-review`, `verify-before-claiming`.


## Decisions already made
- Only the exact pair head == configured work_branch and base == default branch becomes valid; don't widen to prefixes or other heads. Release branches and records merge are unchanged.
- Approval and carry rules apply to that pull request exactly as to any other: owner Approve at the head, carry only over clean tip merges.
- The cached origin ref is current at launch; builds can't fetch. The coordinator sends 'tip moved' when it changes. Don't ask.
- No visual change. Gates: scripts/gate.sh, `python3 -B -m unittest discover -s .agents/skills/verify-merge`, and the full verify-merge.py run against the local hooks and Pi guard. Write report.md with RED, GREEN and all three gate results.


## Scope and boundaries
- Stay in this worktree and branch. Never push or open a pull request. Questions to the coordinator with hc send.
- The integration branch is `feat/docket-dnc.37.3-split-desk` (docket.toml work_branch), never main. When told the tip moved: `git fetch origin feat/docket-dnc.37.3-split-desk && git merge FETCH_HEAD`.


## Browser checks
None.


## Design
None: nothing a user sees changes.


## Done when
- Final gate, after merging the integration tip, from the main checkout's root (the command reads your branch and doesn't touch the main checkout's files; gate.sh takes a machine-wide slot itself): `cd ~/dev/utils/docket && timeout 3600 python3 ~/.agents/skills/dispatch/scripts/closeout.py gate docket-p9m.17 --gate 'nice -n 19 env CARGO_BUILD_JOBS=3 RUST_TEST_THREADS=3 scripts/gate.sh'`. Wrap long test runs in `timeout 600`.
- Report sent as `[docket-p9m.17 report] PATH`.
- After the final commit, record the listed gates for the paths you touched: `(cd "~/dev/utils/docket" && python3 ~/dev/utils/skills/skills/dispatch/scripts/closeout.py gate docket-p9m.17 --gate '<command>')`. Repeat `--gate` in order, one per command, no secrets. It runs in ~/dev/utils/epicclose. Report the exact command list and passing HEAD. If a gate fails, fix it and repeat at the new HEAD.
