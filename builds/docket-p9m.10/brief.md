# Brief: docket-p9m.10

## This build
- Ticket: docket-p9m.10
- Coordinator: Herdr terminal t2j6
- Worktree: ~/dev/utils/mergeorder on feat/docket-p9m.10-merge-order
- Main checkout (ticket repo): ~/dev/utils/docket
- Build name (launch owner): mergeorder
- Base: 9a9b2936e13323bff2473dfffc73ebc953d900e8
- Report: ~/dev/utils/docket/builds/docket-p9m.10/report.md
- Test-session model: anthropic/claude-opus-5-5

## Goal
docket's merge verdict answers blocked (approved false, blockers listing the open blocker IDs) while the ticket named by the pull request's head branch has an open blocker, local or in another repo, even with owner Approve; records-only pull requests are exempt. Exactly the ticket's How to check and the spec's Order acceptance check.


## Read first
- tickets/docket-p9m.10.md
- docs/specs/merge-strategy.md decisions 13 (blocked), 14 step 6, 15, 16 and the Order check
- Store::merge_verdict and the carry code from docket-p9m.8 (crates/docket-core pull/carry.rs, receipt/store.rs, recorded.rs branch_ticket)
- how docket ready reads blockers, including foreign_blockers through the configured repos
- verify-merge SKILL.md (extend its cases; it must still pass)
- AGENTS.md


## Tickets
docket-p9m.10

## Skills
- tdd
- verify-before-claiming
- verify-merge


## Decisions already made
- Step order per decision 14: the blocker check applies after owner_approved, approval_carried and the type rules; records_only is exempt.
- The ticket comes from the head branch name, using branch_ticket from p9m.8. A branch that names no ticket gets no blocker check.
- A blocker is open while its status isn't closed. A foreign blocker docket can't read refuses as unavailable (exit 1), never as approved.
- JSON: reason blocked, approved false, plus blockers (array of IDs), present only with that reason; version stays 1.
- The guards already refuse anything not approved, so no guard change is needed; say so in Merge Danger.
- Tests: Store::merge_verdict with local open and closed blockers, a foreign open, closed and unreadable blocker (reuse the foreign fixtures), Approve plus an open blocker, a carried approval plus an open blocker, and records-only exempt; CLI with fake gh.


## Scope and boundaries
- Stay in this worktree and branch. Never push or open a pull request. Questions to the coordinator with hc send.
- The integration branch is `feat/docket-dnc.37.3-split-desk` (docket.toml work_branch), never main. When told the tip moved: `git fetch origin feat/docket-dnc.37.3-split-desk && git merge FETCH_HEAD`.


## Browser checks
None.


## Design
None: nothing a user sees changes.


## Done when
- Final gate, run from the main checkout after merging the integration tip (gate.sh takes a machine-wide slot itself): `timeout 3600 python3 ~/.agents/skills/dispatch/scripts/closeout.py gate docket-p9m.10 --gate 'nice -n 19 env CARGO_BUILD_JOBS=3 RUST_TEST_THREADS=3 scripts/gate.sh'`. Wrap long test runs in `timeout 600`.
- Report sent as `[docket-p9m.10 report] PATH`.
- After the final commit, record the listed gates for the paths you touched: `(cd "~/dev/utils/docket" && python3 ~/dev/utils/skills/skills/dispatch/scripts/closeout.py gate docket-p9m.10 --gate '<command>')`. Repeat `--gate` in order, one per command, no secrets. It runs in ~/dev/utils/mergeorder. Report the exact command list and passing HEAD. If a gate fails, fix it and repeat at the new HEAD.
