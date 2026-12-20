# Brief: docket-nwi.25

## This build
- Ticket: docket-nwi.25
- Coordinator: Herdr terminal t2j6
- Worktree: ~/dev/utils/selfslot on feat/docket-nwi.25-self-fix-slot
- Main checkout (ticket repo): ~/dev/utils/docket
- Build name (launch owner): selfslot
- Base: 793ad20291e89ba9098e58b966c2a83f140f1ef5
- Report: ~/dev/utils/docket/builds/docket-nwi.25/report.md
- Test-session model: openai-codex/gpt-6.2-sol

## Goal
A self-started fix round on a ticket whose pull request is already open keeps its slot until it reports or releases, so a capacity read never grants another project on top of it. Exactly the ticket's How to check.


## Read first
- tickets/docket-nwi.25.md
- builds/docket-nwi.15/report.md and builds/docket-nwi.15/evidence/ (self-fix-slot.patch is your first red test; self-fix-slot.md has the trace)
- crates/docket-cli/src/slots.rs (done when pickup is InReview, ~370-376; finishing work on in-review tickets, ~403)
- crates/docket-core/src/slots (reading.rs TakeSelf, lifecycle.rs)
- docs/specs/build-slots.md decision 19
- AGENTS.md


## Tickets
docket-nwi.25

## Skills
- tdd
- verify-before-claiming
- principles


## Decisions already made
- Apply the patch first and see it fail with 1+1>1, then make it pass.
- Decide done for finishing jobs from the round's own evidence (a new report or a release), not from the pull request being open; keep any new transition in slots/lifecycle.rs's table.
- Don't change new builds or design rounds, or nwi.23 and nwi.24's matching (nwi.24 is unmerged; avoid touching the same lines where you can).
- No #[ignore] tests.


## Scope and boundaries
- Stay in this worktree and branch. Never push or open a pull request. Questions to the coordinator with hc send.
- The integration branch is `feat/docket-dnc.37.3-split-desk` (docket.toml work_branch), never main. When told the tip moved: `git fetch origin feat/docket-dnc.37.3-split-desk && git merge FETCH_HEAD`.


## Browser checks
None.


## Design
None: nothing a user sees changes.


## Done when
- Final gate, after merging the integration tip, from the main checkout's root (the command reads your branch and doesn't touch the main checkout's files; gate.sh takes a machine-wide slot itself): `cd ~/dev/utils/docket && timeout 3600 python3 ~/.agents/skills/dispatch/scripts/closeout.py gate docket-nwi.25 --gate 'nice -n 19 env CARGO_BUILD_JOBS=3 RUST_TEST_THREADS=3 scripts/gate.sh'`. Wrap long test runs in `timeout 600`.
- Report sent as `[docket-nwi.25 report] PATH`.
- After the final commit, record the listed gates for the paths you touched: `(cd "~/dev/utils/docket" && python3 ~/dev/utils/skills/skills/dispatch/scripts/closeout.py gate docket-nwi.25 --gate '<command>')`. Repeat `--gate` in order, one per command, no secrets. It runs in ~/dev/utils/selfslot. Report the exact command list and passing HEAD. If a gate fails, fix it and repeat at the new HEAD.
