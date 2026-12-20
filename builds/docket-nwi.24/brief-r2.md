# Brief: docket-nwi.24

## This build
- Ticket: docket-nwi.24
- Coordinator: Herdr terminal t2j6
- Worktree: ~/dev/utils/roundgrant on feat/docket-nwi.24-round-grants
- Main checkout (ticket repo): ~/dev/utils/docket
- Build name (launch owner): roundgrant
- Base: 793ad20291e89ba9098e58b966c2a83f140f1ef5
- Report: ~/dev/utils/docket/builds/docket-nwi.24/report-r2.md
- Test-session model: openai-codex/gpt-6.2-sol

## Goal
Close the two grant cases docket-nwi.23 left open: a fix round sent into an existing terminal that starts and ends between reads uses its grant without a lapse, and a launch that reports idle before its first working turn isn't later reported as started without a grant. Exactly the ticket's How to check.


## This round
nwi.23 merged into the work branch as #426, so your branch no longer needs to carry its commits separately.
1. Fetch and merge origin/feat/docket-dnc.37.3-split-desk (now fe67aacf or later) into your branch. Resolve any conflicts keeping both sides' intent; nwi.25 (#430, unmerged) also touches slot reading, so don't pre-empt it.
2. Re-run your slot tests and the recorded gate on the merged head. Write report-r2.md saying what the merge changed (if anything) and the new gate receipt.
3. Commit on your branch. Never push.

## Read first
- tickets/docket-nwi.24.md
- builds/docket-nwi.23/report.md (what nwi.23 changed and why these two were left)
- crates/docket-core/src/slots (lifecycle.rs, reading.rs, history) and crates/docket-core/src/herdr.rs live_snapshot
- docs/specs/build-slots.md
- AGENTS.md


## Tickets
docket-nwi.24

## Skills
- tdd
- verify-before-claiming
- principles


## Decisions already made
- Record which terminal (and, if Herdr exposes one, which turn) a grant went to, so a round's start can be told from the terminal's earlier done state; state the evidence you use and why it's sound.
- Declare any new slot transition in slots/lifecycle.rs's table first, as nwi.23 did; no ad hoc branches.
- Keep new builds and design rounds as nwi.23 left them, and keep the running count unchanged.
- If proving a round ran needs data Herdr doesn't give, stop and send the question with what you found instead of guessing.
- Tests at the CLI seam with the fake Herdr, as nwi.23's slots tests do.


## Scope and boundaries
- Stay in this worktree and branch. Never push or open a pull request. Questions to the coordinator with hc send.
- The integration branch is `feat/docket-dnc.37.3-split-desk` (docket.toml work_branch), never main. When told the tip moved: `git fetch origin feat/docket-dnc.37.3-split-desk && git merge FETCH_HEAD`.


## Browser checks
None.


## Design
None: nothing a user sees changes.

## Done when
- Final gate, after merging the integration tip, from the main checkout's root (the command reads your branch and doesn't touch the main checkout's files; gate.sh takes a machine-wide slot itself): `cd ~/dev/utils/docket && timeout 3600 python3 ~/.agents/skills/dispatch/scripts/closeout.py gate docket-nwi.24 --gate 'nice -n 19 env CARGO_BUILD_JOBS=3 RUST_TEST_THREADS=3 scripts/gate.sh'`. Wrap long test runs in `timeout 600`.
- Report sent as `[docket-nwi.24 report] PATH`.
- After the final commit, record the listed gates for the paths you touched: `(cd "~/dev/utils/docket" && python3 ~/dev/utils/skills/skills/dispatch/scripts/closeout.py gate docket-nwi.24 --gate '<command>')`. Repeat `--gate` in order, one per command, no secrets. It runs in ~/dev/utils/roundgrant. Report the exact command list and passing HEAD. If a gate fails, fix it and repeat at the new HEAD.
