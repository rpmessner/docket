# Brief: docket-p9m.14

## This build
- Ticket: docket-p9m.14
- Coordinator: Herdr terminal t2j6
- Worktree: ~/dev/utils/carryproof on feat/docket-p9m.14-carry-proof
- Main checkout (ticket repo): ~/dev/utils/docket
- Build name (launch owner): carryproof
- Base: 9a9b2936e13323bff2473dfffc73ebc953d900e8
- Report: ~/dev/utils/docket/builds/docket-p9m.14/report-r2.md
- Test-session model: openai-codex/gpt-6.2-sol

## Goal
Run the create-formal-verification-skill procedure on docket's carry rule and leave a repo-local verify skill that checks: a head reads approval_carried only if its tree equals the clean merge of an owner-approved head with base commits, at every step of its chain. Exactly the ticket's How to check. The owner's Go on this ticket is the owner starting that skill.


## This round
You're resuming docket-p9m.14 in its existing worktree (`~/dev/utils/carryproof`, branch `feat/docket-p9m.14-carry-proof`). An earlier session there built most of `.agents/skills/verify-carry/` and `crates/docket-core/tests/carry_model.rs` (uncommitted) and found a real counterexample: a system Git attributes file (`a.txt merge=union`) made a conflicting re-merge come out clean, so the carry check allowed it. Read `builds/docket-p9m.14/report.md` and its evidence in the main checkout.

That hole has since been fixed by p9m.18 (#427, merged): carry's Git commands now run with `GIT_CONFIG_NOSYSTEM=1` and `GIT_ATTR_NOSYSTEM=1`.

1. The earlier session's files are stashed in this worktree (`git stash list`: "p9m.14 first session wip"; a copy is in /tmp/claude-1000/s/154433767668/scratchpad/p9m14-wip). Run `git stash pop`, commit them as work in progress, then merge `origin/feat/docket-dnc.37.3-split-desk` (9d4c274f, current; you can't fetch and don't need to).
2. Finish the skill so it follows `.agents/skills/verify-merge`'s pattern: SKILL.md with sync commits and stated bounds, a runnable script, and a seeded-bug check that must fail. Include the system-attributes case as a regression the model covers, and confirm it now passes on the tip.
3. p9m.15 (#429, unmerged) adds a GitHub base-ref corroboration step to the carry. Model the carry as it is on 9d4c274f, and say in report-r2.md what changes once #429 merges.
4. If the check finds another real hole, stop and report it with the failing chain; don't change product code here.
5. Run the new skill's command, the seeded-bug check, and the full gate (`nice -n 19 env CARGO_BUILD_JOBS=3 RUST_TEST_THREADS=3 scripts/gate.sh`). Commit. Write report-r2.md and send me its path. Never push.

## Read first
- tickets/docket-p9m.14.md
- ~/.agents/skills/create-formal-verification-skill/SKILL.md (follow it as the procedure)
- docs/specs/merge-strategy.md decision 9 and the design pack's Formal check line
- crates/docket-core/src/pull/carry.rs and carry/git.rs (docket-p9m.8), receipt/store.rs
- the house example .agents/skills/verify-merge
- AGENTS.md


## Tickets
docket-p9m.14

## Skills
- create-formal-verification-skill
- verify-before-claiming


## Decisions already made
- The property is exactly the pack's line. Model the commit-graph walk (two parents, second parent on the base's first-parent line, tree equals the default merge, the 64-commit limit, nearest approved head) and the visual-overlap refusal.
- Pick the tool the skill recommends; it must run offline and be callable from scripts/gate.sh or documented as an external check like verify-merge.
- Show it fails on a seeded bug (for example accepting a merge whose tree differs, or a second parent off the base line) and passes on the real code.
- No product behaviour change. A real violation stops the build: report the trace instead of fixing it.


## Scope and boundaries
- Stay in this worktree and branch. Never push or open a pull request. Questions to the coordinator with hc send.
- The integration branch is `feat/docket-dnc.37.3-split-desk` (docket.toml work_branch), never main. When told the tip moved: `git fetch origin feat/docket-dnc.37.3-split-desk && git merge FETCH_HEAD`.


## Browser checks
None.


## Design
None: nothing a user sees changes.

## Done when
- Final gate, run from the main checkout after merging the integration tip (gate.sh takes a machine-wide slot itself): `cd ~/dev/utils/docket && timeout 3600 python3 ~/.agents/skills/dispatch/scripts/closeout.py gate docket-p9m.14 --gate 'nice -n 19 env CARGO_BUILD_JOBS=3 RUST_TEST_THREADS=3 scripts/gate.sh'`. Wrap long test runs in `timeout 600`.
- Report sent as `[docket-p9m.14 report] PATH`.
- After the final commit, record the listed gates for the paths you touched: `(cd "~/dev/utils/docket" && python3 ~/dev/utils/skills/skills/dispatch/scripts/closeout.py gate docket-p9m.14 --gate '<command>')`. Repeat `--gate` in order, one per command, no secrets. It runs in ~/dev/utils/carryproof. Report the exact command list and passing HEAD. If a gate fails, fix it and repeat at the new HEAD.
