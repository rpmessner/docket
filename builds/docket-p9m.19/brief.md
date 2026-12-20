# Brief: docket-p9m.19

## This build
- Ticket: docket-p9m.19
- Coordinator: Herdr terminal t2j6
- Worktree: ~/dev/utils/collide on spec/docket-p9m.19-collisions
- Main checkout (ticket repo): ~/dev/utils/docket
- Build name (launch owner): collide
- Base: 9d4c274f6ca2c06c0f2a86c626ce7ad56c5a7cfc
- Report: ~/dev/utils/docket/builds/docket-p9m.19/report.md
- Test-session model: openai-codex/gpt-6.2-sol

## Goal
Write the spec for docket-p9m.19 (planning only, no product code): (1) mine the evidence for which files and areas make open pull requests conflict, and how often, across docket, skills and dotfiles; (2) specify collision determination before a build slot is granted (predict overlap with running builds and open pull requests) and what happens on a predicted collision. The owner approves the spec before anything is built.


## Read first
- `AGENTS.md`; `docket show docket-p9m.19` (including the owner's words) and `docs/specs/merge-strategy.md` and `docs/specs/build-slots.md` with their design packs, in `~/dev/utils/docket`. The p9m.7 baseline: 26 conflict send-backs in a week, 68% of merges needed a tip merge.


## Tickets
docket-p9m.19

## Skills
- `research` for part 1: mine `docket pull sent-back`, merged pull requests and their changed files (`gh pr list --state merged --json files` per repo; gh works read-only for you if it's authenticated, otherwise use the local git history of each repo's main and work branches) in docket, skills (~/dev/utils/skills) and dotfiles (~/dev/dotfiles). Save the findings as a research file under docs/research/.
- `tight-spec` for the spec, `design-pack` for its state and flow views (the slot grant with a collision check is a state machine: use the `principles` state-machine-skeleton rule).
- `verify-before-claiming`.


## Decisions already made
- The approved merge-strategy decisions (merge commit, carried approval, merge order) are fixed; the spec works within them.
- Questions for the owner go to me as one numbered docket round (tight-spec's docket rounds), each with your recommendation; don't ask in chat and don't wait idle: keep working on what doesn't depend on the answer.
- Spec path: use `docket doc path spec docket-p9m.19` (or docs/specs/collision.md if that's what the tickets skill says) and its design pack beside it. No code changes.
- The cached origin ref is current at launch; you can't fetch, and don't need to. Write report.md with the evidence summary, the spec and pack paths, and the questions round, and send me its path.


## Scope and boundaries
- Stay in this worktree and branch. Never push or open a pull request. Questions to the coordinator with hc send.
- The integration branch is `feat/docket-dnc.37.3-split-desk` (docket.toml work_branch), never main. When told the tip moved: `git fetch origin feat/docket-dnc.37.3-split-desk && git merge FETCH_HEAD`.


## Browser checks
None.


## Design
None: nothing a user sees changes.


## Done when
- Final gate, after merging the integration tip, from the main checkout's root (the command reads your branch and doesn't touch the main checkout's files; gate.sh takes a machine-wide slot itself): `cd ~/dev/utils/docket && timeout 3600 python3 ~/.agents/skills/dispatch/scripts/closeout.py gate docket-p9m.19 --gate 'nice -n 19 env CARGO_BUILD_JOBS=3 RUST_TEST_THREADS=3 scripts/gate.sh'`. Wrap long test runs in `timeout 600`.
- Report sent as `[docket-p9m.19 report] PATH`.
- After the final commit, record the listed gates for the paths you touched: `(cd "~/dev/utils/docket" && python3 ~/dev/utils/skills/skills/dispatch/scripts/closeout.py gate docket-p9m.19 --gate '<command>')`. Repeat `--gate` in order, one per command, no secrets. It runs in ~/dev/utils/collide. Report the exact command list and passing HEAD. If a gate fails, fix it and repeat at the new HEAD.
