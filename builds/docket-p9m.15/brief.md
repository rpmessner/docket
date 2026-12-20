# Brief: docket-p9m.15

## This build
- Ticket: docket-p9m.15
- Coordinator: Herdr terminal t2j6
- Worktree: ~/dev/utils/carrycheck on feat/docket-p9m.15-carry-github
- Main checkout (ticket repo): ~/dev/utils/docket
- Build name (launch owner): carrycheck
- Base: 9a9b2936e13323bff2473dfffc73ebc953d900e8
- Report: ~/dev/utils/docket/builds/docket-p9m.15/report.md
- Test-session model: anthropic/claude-opus-5-5

## Goal
A carried approval also requires each carried second parent to be on GitHub's base branch, not only on the cached origin/<base>, so moving the local cache can't produce approval_carried. Exactly the ticket's How to check.


## Read first
- tickets/docket-p9m.15.md
- crates/docket-core/src/pull/carry.rs and carry/git.rs, receipt/store.rs (docket-p9m.8)
- forge.rs and how docket pull show reads the pull request from gh today (which fields, how many calls)
- docs/specs/merge-strategy.md decision 9
- verify-merge SKILL.md
- AGENTS.md


## Tickets
docket-p9m.15

## Skills
- tdd
- verify-before-claiming
- verify-merge


## Decisions already made
- Corroborate through GitHub data with at most one extra gh call per carried verdict (for example the compare endpoint between the base branch and each second parent, or the base branch's commit list since A). Prefer data docket already fetches.
- Fail closed: if GitHub can't be read, the verdict is unavailable, never approval_carried.
- Only the carry path pays the cost; every other verdict keeps its current gh calls.
- Tests with the fake gh: a second parent on the cached base but not on GitHub's base reads stale; a real tip merge still carries; an unreadable GitHub answer reads unavailable.


## Scope and boundaries
- Stay in this worktree and branch. Never push or open a pull request. Questions to the coordinator with hc send.
- The integration branch is `feat/docket-dnc.37.3-split-desk` (docket.toml work_branch), never main. When told the tip moved: `git fetch origin feat/docket-dnc.37.3-split-desk && git merge FETCH_HEAD`.


## Browser checks
None.


## Design
None: nothing a user sees changes.


## Done when
- Final gate, run from the main checkout after merging the integration tip (gate.sh takes a machine-wide slot itself): `cd ~/dev/utils/docket && timeout 3600 python3 ~/.agents/skills/dispatch/scripts/closeout.py gate docket-p9m.15 --gate 'nice -n 19 env CARGO_BUILD_JOBS=3 RUST_TEST_THREADS=3 scripts/gate.sh'`. Wrap long test runs in `timeout 600`.
- Report sent as `[docket-p9m.15 report] PATH`.
- After the final commit, record the listed gates for the paths you touched: `(cd "~/dev/utils/docket" && python3 ~/dev/utils/skills/skills/dispatch/scripts/closeout.py gate docket-p9m.15 --gate '<command>')`. Repeat `--gate` in order, one per command, no secrets. It runs in ~/dev/utils/carrycheck. Report the exact command list and passing HEAD. If a gate fails, fix it and repeat at the new HEAD.
