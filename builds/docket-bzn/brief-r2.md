# Brief: docket-bzn

## This build
- Ticket: docket-bzn
- Coordinator: Herdr terminal t2j6
- Worktree: ~/dev/utils/mergetypes on feat/docket-bzn-merge-types
- Main checkout (ticket repo): ~/dev/utils/docket
- Build name (launch owner): mergetypes
- Base: 9a9b2936e13323bff2473dfffc73ebc953d900e8
- Report: ~/dev/utils/docket/builds/docket-bzn/report-r2.md
- Test-session model: openai-codex/gpt-6.2-sol

## Goal
docket pull show answers type_personal or type_prototyping (approved true) when a pull request's project type and that type's conditions hold at the pinned head, per skills' merge-types spec; production answers stay byte for byte as today. Exactly the ticket's How to check.


## This round
#423 was sent back: it conflicts with the work branch (now 7eb28887 or later; since your publish, nwi.14, 6wr, p9m.11, nwi.23, p9m.18, zrv, nwi.25 and c9s.1 merged). dotfiles' projects-file guard (dot-27g.2) has landed, so nothing else blocks it.
1. Fetch and merge origin/feat/docket-dnc.37.3-split-desk into your branch. Resolve conflicts keeping both sides' intent; p9m.18 changed git environment handling in carry, and m5x (#431, unmerged) will drop the foreman registry reader, so don't add new reads of foreman's files.
2. Re-run your focused merge-settings tests and the recorded gate on the merged head. Write report-r2.md: what conflicted, how you resolved each, and the new gate receipt.
3. Commit on your branch. Never push.

## Read first
- tickets/docket-bzn.md (including Notes: the registry moved to ~/.config/docket/projects.toml in docket-to0; decision 17 of merge-strategy)
- ~/dev/utils/skills/docs/specs/merge-types.md (decisions 5-11 and the verdict table)
- skills factory/factory.yaml (the merge-types table from sk-zss.1) and how the stage log records the head
- docs/specs/merge-strategy.md decision 14 (verdict order: owner_approved, approval_carried, type rules, records_only, then blocked)
- Store::merge_verdict, pull/carry.rs (docket-p9m.8), records_merge reading of cached origin/<default>, the project registry code from docket-to0
- verify-merge SKILL.md
- AGENTS.md


## Tickets
docket-bzn

## Skills
- tdd
- verify-before-claiming
- verify-merge


## Decisions already made
- Type and protected_paths live in the owner's project settings in docket's registry (~/.config/docket/projects.toml and projects.local.toml), owner-only; a missing type means production. Agents can't write them.
- Read the merge-types table from skills' factory/factory.yaml on skills' default branch, cached, like records_merge reads docket.toml.
- The verdict is a pure function in docket-core with one test per row of the spec's table plus the head-moved case.
- A carried approval (approval_carried) counts as owner Approve for protected paths and one-way doors. Carry merge-types' review-clean evidence across a clean tip-merge chain the same way approval carries (merge-strategy decision 17), using p9m.8's carry walk.
- Production answers: byte for byte unchanged (CLI test).
- Guards refuse unknown reasons until they learn them; name that in Merge Danger.


## Scope and boundaries
- Stay in this worktree and branch. Never push or open a pull request. Questions to the coordinator with hc send.
- The integration branch is `feat/docket-dnc.37.3-split-desk` (docket.toml work_branch), never main. When told the tip moved: `git fetch origin feat/docket-dnc.37.3-split-desk && git merge FETCH_HEAD`.


## Browser checks
None.


## Design
None: nothing a user sees changes.

## Done when
- Final gate, run from the main checkout after merging the integration tip (gate.sh takes a machine-wide slot itself): `cd ~/dev/utils/docket && timeout 3600 python3 ~/.agents/skills/dispatch/scripts/closeout.py gate docket-bzn --gate 'nice -n 19 env CARGO_BUILD_JOBS=3 RUST_TEST_THREADS=3 scripts/gate.sh'`. Wrap long test runs in `timeout 600`.
- Report sent as `[docket-bzn report] PATH`.
- After the final commit, record the listed gates for the paths you touched: `(cd "~/dev/utils/docket" && python3 ~/dev/utils/skills/skills/dispatch/scripts/closeout.py gate docket-bzn --gate '<command>')`. Repeat `--gate` in order, one per command, no secrets. It runs in ~/dev/utils/mergetypes. Report the exact command list and passing HEAD. If a gate fails, fix it and repeat at the new HEAD.
