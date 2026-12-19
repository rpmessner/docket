# Brief: docket-p9m.8

## This build
- Ticket: docket-p9m.8
- Coordinator: Herdr terminal t2j6
- Worktree: ~/dev/utils/carryapproval on feat/docket-p9m.8-carry-approval
- Main checkout (ticket repo): ~/dev/utils/docket
- Build name (launch owner): carryapproval
- Base: 38bc5f4544d40289f9d6d2d39dd9d5c4b22b5970
- Report: ~/dev/utils/docket/builds/docket-p9m.8/report.md
- Test-session model: anthropic/claude-opus-5-5

## Goal
docket's merge verdict answers approval_carried (approved true, approved_head A) when every commit from the owner-approved head A to the current head H is a clean tip merge, per the merge-strategy spec. Exactly the ticket's How to check and the spec's Carry and No carry acceptance checks.


## Read first
- tickets/docket-p9m.8.md
- docs/specs/merge-strategy.md (decisions 9, 12, 13, 14 steps 3-4, 17; 'A pull request after main moves' table; Carry and No carry checks)
- docs/specs/merge-strategy.design.md
- Store::merge_verdict, the pull records and approves in crates/docket-core (question/record.rs, pull*), forge.rs
- skills docs/specs/merge-types.md decisions 8 and 10 (the shared verdict seam; review-clean evidence)
- .agents/skills/verify-merge/SKILL.md (verify-merge must still pass; extend its cases for the new reason)
- AGENTS.md


## Tickets
docket-p9m.8

## Skills
- tdd
- verify-before-claiming
- verify-merge


## Decisions already made
- Clean tip merge: exactly two parents; first parent is the previous commit on the A→H chain; second parent is on the base's first-parent line; tree equals git's default three-way merge of the parents with no conflict and no locally configured merge driver (for example git merge-tree --write-tree with drivers off). Computed from local objects; never fetch.
- Pictures: when the ticket is visual and the merge changed a path the pull request itself changes (paths changed A→H intersected with merge-base→A), refuse to carry (stale).
- A carried approval also carries merge-types' review-clean evidence, and counts as owner Approve for protected paths and one-way doors.
- JSON version stays 1; approved_head appears only with reason approval_carried; approved_at is A's approval time. Production answers are byte for byte unchanged otherwise.
- Guards: the dotfiles hook and skills closeout refuse unknown reasons; that's expected until their tickets land. Say so in Merge Danger.
- Test seam: temporary git repos in docket-core tests, one per row of the after-main-moves table and each No carry case (hand-resolved conflict, extra edit, extra commit, rebase, second parent off main, visual overlap); CLI tests with the fake gh.


## Scope and boundaries
- Stay in this worktree and branch. Never push or open a pull request. Questions to the coordinator with hc send.
- The integration branch is `feat/docket-dnc.37.3-split-desk` (docket.toml work_branch), never main. When told the tip moved: `git fetch origin feat/docket-dnc.37.3-split-desk && git merge FETCH_HEAD`.


## Browser checks
None.


## Design
None: nothing a user sees changes.


## Done when
- Final gate, run from the main checkout after merging the integration tip (gate.sh takes a machine-wide slot itself): `timeout 3600 python3 ~/.agents/skills/dispatch/scripts/closeout.py gate docket-p9m.8 --gate 'nice -n 19 env CARGO_BUILD_JOBS=3 RUST_TEST_THREADS=3 scripts/gate.sh'`. Wrap long test runs in `timeout 600`.
- Report sent as `[docket-p9m.8 report] PATH`.
- After the final commit, record the listed gates for the paths you touched: `(cd "~/dev/utils/docket" && python3 ~/dev/utils/skills/skills/dispatch/scripts/closeout.py gate docket-p9m.8 --gate '<command>')`. Repeat `--gate` in order, one per command, no secrets. It runs in ~/dev/utils/carryapproval. Report the exact command list and passing HEAD. If a gate fails, fix it and repeat at the new HEAD.
