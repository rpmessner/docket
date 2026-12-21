# Brief: docket-m5x

## This build
- Ticket: docket-m5x
- Coordinator: Herdr terminal t2j6
- Worktree: ~/dev/utils/noforeman on feat/docket-m5x-drop-foreman
- Main checkout (ticket repo): ~/dev/utils/docket
- Build name (launch owner): noforeman
- Base: 793ad20291e89ba9098e58b966c2a83f140f1ef5
- Report: ~/dev/utils/docket/builds/docket-m5x/report-r2.md
- Test-session model: openai-codex/gpt-6.2-sol

## Goal
docket stops reading or taking anything with foreman's name: no .foreman-write-lock, no fallback to ~/.config/foreman when docket's registry is missing (and no notice about it), no FOREMAN_ACTOR. Exactly the ticket's How to check.


## This round
#431 conflicts with the work branch after #433 (docket-f2t) merged. Integration tip is 9d4c274f; your cached origin ref already has it.

1. `git merge origin/feat/docket-dnc.37.3-split-desk` into your branch. Resolve every conflict so both sides' intent survives: #433's change stays, and your removal of the foreman fallbacks (old lock, registry and actor names) still holds. Don't reintroduce anything you removed.
2. Re-run the focused tests for each conflicted file, then the gate `nice -n 19 env CARGO_BUILD_JOBS=3 RUST_TEST_THREADS=3 scripts/gate.sh`.
3. Write `report-r2.md`: the conflicted files, how each was resolved, the gate result and the new head. Send me its path. Don't push.

Before merge (owner's note, not for you to do): the coordinator asks the work_mac docket session for a read-only check that docket's own registry exists there.

## Read first
- tickets/docket-m5x.md
- tickets/docket-to0.md (what added the fallbacks)
- crates/docket-core: the write lock, legacy_registry_dir and its notice, the actor lookup; rg -n -i foreman crates/ to find every use
- AGENTS.md


## Tickets
docket-m5x

## Skills
- tdd
- verify-before-claiming


## Decisions already made
- Remove the fallbacks and their tests; the missing-registry error should name docket's registry path and how to create it.
- Keep docket's own registry, lock and DOCKET_ACTOR unchanged.
- Don't touch tickets, docs history or other repos; list in the report any remaining 'foreman' mentions you left on purpose and why.
- Tests: foreman's folder present and no docket registry reports the missing registry; a write takes only .docket-write-lock; FOREMAN_ACTOR is ignored.


## Scope and boundaries
- Stay in this worktree and branch. Never push or open a pull request. Questions to the coordinator with hc send.
- The integration branch is `feat/docket-dnc.37.3-split-desk` (docket.toml work_branch), never main. When told the tip moved: `git fetch origin feat/docket-dnc.37.3-split-desk && git merge FETCH_HEAD`.


## Browser checks
None.


## Design
None: nothing a user sees changes.

## Done when
- Final gate, after merging the integration tip, from the main checkout's root (the command reads your branch and doesn't touch the main checkout's files; gate.sh takes a machine-wide slot itself): `cd ~/dev/utils/docket && timeout 3600 python3 ~/.agents/skills/dispatch/scripts/closeout.py gate docket-m5x --gate 'nice -n 19 env CARGO_BUILD_JOBS=3 RUST_TEST_THREADS=3 scripts/gate.sh'`. Wrap long test runs in `timeout 600`.
- Report sent as `[docket-m5x report] PATH`.
- After the final commit, record the listed gates for the paths you touched: `(cd "~/dev/utils/docket" && python3 ~/dev/utils/skills/skills/dispatch/scripts/closeout.py gate docket-m5x --gate '<command>')`. Repeat `--gate` in order, one per command, no secrets. It runs in ~/dev/utils/noforeman. Report the exact command list and passing HEAD. If a gate fails, fix it and repeat at the new HEAD.
