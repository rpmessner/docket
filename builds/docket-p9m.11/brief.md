# Brief: docket-p9m.11

## This build
- Ticket: docket-p9m.11
- Coordinator: Herdr terminal t2j6
- Worktree: ~/dev/utils/epicbranch on feat/docket-p9m.11-epic-branch
- Main checkout (ticket repo): ~/dev/utils/docket
- Build name (launch owner): epicbranch
- Base: 793ad20291e89ba9098e58b966c2a83f140f1ef5
- Report: ~/dev/utils/docket/builds/docket-p9m.11/report.md
- Test-session model: openai-codex/gpt-6.2-sol

## Goal
docket records which epic a work branch serves and until when, warns when that branch should go back to main (epic closed, end reached, or 3 days behind main), and treats declared release branches (like staging) as release_branch: never warned about, never agent-merged. Exactly the ticket's How to check and the spec's Branch warnings acceptance check.


## Read first
- tickets/docket-p9m.11.md (Details list the spec decisions)
- docs/specs/merge-strategy.md decisions 2, 4, 13, 14 step 2, 18-21, the epic work-branch lifecycle table and its rules, acceptance check Branch warnings; docs/specs/merge-strategy.design.md
- how docket.toml is read today (work_branch, records_merge, advisory_checks), docket branch --json, docket check warnings
- Store::merge_verdict and the records-only path (receipt/store.rs, pull/), including p9m.8 carry and p9m.10 blocked
- verify-merge SKILL.md (extend its cases if the verdict changes)
- docs/coordinator.md and README sections on work branches
- AGENTS.md


## Tickets
docket-p9m.11

## Skills
- tdd
- verify-before-claiming
- verify-merge


## Decisions already made
- New docket.toml keys: work_branch_epic (ticket ID), work_branch_until (an RFC 3339 date or the word 'epic-close'; any other free text is refused by docket check), release_branches (list of branch names). One work branch per repo.
- '3 days behind' means the oldest commit on the default branch's first-parent line that the work branch lacks is older than 72 hours, read from cached origin refs with no fetch.
- Warnings appear in docket check and in docket branch --json (a warnings array), never as errors; a work branch with no epic recorded warns.
- A pull request into a declared release branch answers reason release_branch, approved false; guards already refuse anything not approved. Say so in Merge Danger.
- records_merge also applies to records-only pull requests into the default branch when the default branch is the work branch.
- Add the replay check: on docket's own history, the old split-desk work branch would have warned on 2026-12-14 (a test over a fixture shaped like it, not the live repo).
- Update docs/coordinator.md and the README's work-branch lines.


## Scope and boundaries
- Stay in this worktree and branch. Never push or open a pull request. Questions to the coordinator with hc send.
- The integration branch is `feat/docket-dnc.37.3-split-desk` (docket.toml work_branch), never main. When told the tip moved: `git fetch origin feat/docket-dnc.37.3-split-desk && git merge FETCH_HEAD`.


## Browser checks
None.


## Design
None: nothing a user sees changes.


## Done when
- Final gate, after merging the integration tip, from the main checkout's root (the command reads your branch and doesn't touch the main checkout's files; gate.sh takes a machine-wide slot itself): `cd ~/dev/utils/docket && timeout 3600 python3 ~/.agents/skills/dispatch/scripts/closeout.py gate docket-p9m.11 --gate 'nice -n 19 env CARGO_BUILD_JOBS=3 RUST_TEST_THREADS=3 scripts/gate.sh'`. Wrap long test runs in `timeout 600`.
- Report sent as `[docket-p9m.11 report] PATH`.
- After the final commit, record the listed gates for the paths you touched: `(cd "~/dev/utils/docket" && python3 ~/dev/utils/skills/skills/dispatch/scripts/closeout.py gate docket-p9m.11 --gate '<command>')`. Repeat `--gate` in order, one per command, no secrets. It runs in ~/dev/utils/epicbranch. Report the exact command list and passing HEAD. If a gate fails, fix it and repeat at the new HEAD.
