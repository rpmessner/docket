# Brief: docket-p9m.14

## This build
- Ticket: docket-p9m.14
- Coordinator: Herdr terminal t2j6
- Worktree: ~/dev/utils/carryproof on feat/docket-p9m.14-carry-proof
- Main checkout (ticket repo): ~/dev/utils/docket
- Build name (launch owner): carryproof
- Base: 9a9b2936e13323bff2473dfffc73ebc953d900e8
- Report: ~/dev/utils/docket/builds/docket-p9m.14/report.md
- Test-session model: anthropic/claude-opus-5-5

## Goal
Run the create-formal-verification-skill procedure on docket's carry rule and leave a repo-local verify skill that checks: a head reads approval_carried only if its tree equals the clean merge of an owner-approved head with base commits, at every step of its chain. Exactly the ticket's How to check. The owner's Go on this ticket is the owner starting that skill.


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
