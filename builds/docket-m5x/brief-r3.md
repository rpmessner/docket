# Brief: docket-m5x

## This build
- Ticket: docket-m5x
- Coordinator: Herdr terminal t4d6
- Worktree: ~/dev/utils/noforeman on feat/docket-m5x-drop-foreman
- Main checkout (ticket repo): ~/dev/utils/docket
- Build name (launch owner): noforeman
- Base: 793ad20291e89ba9098e58b966c2a83f140f1ef5
- Report: ~/dev/utils/docket/builds/docket-m5x/report-r3.md
- Test-session model: openai-codex/gpt-6.2-sol

## Goal
docket stops reading or taking anything with foreman's name: no .foreman-write-lock, no fallback to ~/.config/foreman when docket's registry is missing (and no notice about it), no FOREMAN_ACTOR. Exactly the ticket's How to check.


## This round

Your pull request conflicts with the integration branch feat/docket-dnc.37.3-split-desk, which has moved: 15 pull requests just merged (tip now 3abd2c9b), among them #459 (collision spec, docs), p9m.15 (carry checks), bzn (typed merge verdict), xsb, xg4.24/.25/.27/.28/.33/.34/.36, 3gh, 11u (write lock), p9m.14, p9m.17, ynu and nwi.27. The cached origin ref is current.

1. Merge origin/feat/docket-dnc.37.3-split-desk into your branch, with no rebase. Resolve each conflict by keeping both sides' intent. If a resolution needs a product decision, ask me before choosing.
2. Rerun your gates (scripts/gate.sh, plus any your report named). If the change is visual and the merge changed what your screens show, retake the after captures.
3. Update report.md with the merge commit, each conflict and how you resolved it, and the gate results at the new head. Send me its path. Don't push.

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
