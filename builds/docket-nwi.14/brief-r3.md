# Brief: docket-nwi.14

## This build
- Ticket: docket-nwi.14
- Coordinator: Herdr terminal t2j6
- Worktree: ~/dev/utils/slotholds on feat/docket-nwi.14-refuse-slot-holds
- Main checkout (ticket repo): ~/dev/utils/docket
- Build name (launch owner): slotholds
- Base: 5cf1ebd33cd9c206b39aa89dd656e4e6031d1427
- Report: ~/dev/utils/docket/builds/docket-nwi.14/report-r3.md
- Test-session model: anthropic/claude-haiku-5-5

## Goal
docket hold refuses a new hold whose reason is a slot wait (build slot, build limit, capacity, slots in use), with: "This hold is a slot wait. Docket shows slot waits itself: leave the ticket as waiting for a slot." Holds on real dependencies with unrelated reasons still work.


## This round
#399 (feat/docket-nwi.14-refuse-slot-holds) conflicts with the work branch feat/docket-dnc.37.3-split-desk, which has moved on (nwi.13 slot grants #415, p9m.8, p9m.10, n36 and others merged).
1. Merge origin/feat/docket-dnc.37.3-split-desk into your branch (fetch first). Resolve conflicts keeping both sides' intent: nwi.13's grant model (grants, lapse, pause, `docket capacity` next/granted/waiting) is now the base; your rule that slot holds are refused must sit on top of it, not restore the old slot-wait holds.
2. Re-run your tests and the recorded gates against the merged head; fix anything the merge broke. Don't change behaviour beyond resolving the conflict, and say in report-r3.md exactly what you changed while resolving and why.
3. Commit the merge on your branch. Never push.

## Read first
- tickets/docket-nwi.14.md
- docs/specs/build-slots.md decision 11 and the Holds check
- the hold creation code in docket-core and the hold CLI
- AGENTS.md


## Tickets
docket-nwi.14

## Skills
- tdd
- verify-before-claiming

- `verify-before-claiming` before writing the report.
- `code-review` on your diff against 5cf1ebd33cd9c206b39aa89dd656e4e6031d1427: Standards then Spec (the tickets above), plus Risk for persistence, wire formats, public APIs, shared config or concurrency. Run axes in this session, without subagents. Fix Critical and Important findings before the final gate.

## Decisions already made
- Refuse only at creation; existing holds are untouched and still load.
- Match on the reason text with a small, tested word list (for example 'build slot', 'slot wait', 'build limit', 'of N in use', 'capacity'); test both refusals and near-misses that must still pass (for example a hold on a ticket whose title has 'capacity' in it, or a reason that names docket capacity output as evidence of something else).
- Same refusal for every waits_on kind, including condition holds.
- No change to how slot waits are shown; that's nwi.11 and nwi.13.


## Scope and boundaries
- Stay in this worktree and branch. Never push or open a pull request. Questions to the coordinator with hc send.


## Browser checks
None.

For a registered app, use `devserve`. It finds the app folder from anywhere in the worktree. If it lists several apps, choose the one under test. For user-facing work, start from this worktree with `DEVSERVE_OWNER=try-it-docket-nwi.14 devserve up`; otherwise use the launch owner slotholds. Confirm `devserve ls --json` shows this worktree and owner; report unit, URL, database and browser evidence. Report startup or ownership failure rather than improvising a server. For user-facing work, use `walkthrough` to write `builds/docket-nwi.14/walkthrough.json`, seed this preview and run `walkthrough record` against it. Leave the preview running for coordinator close-out; screenshots remain required.
For an unregistered app, use separate ports and a database unique to this worktree. Registration needs operator approval.

## Design
None: nothing a user sees changes.

## Done when
- Final gate under the shared lock, run from the main checkout: `flock /tmp/claude-1000/s/154433767668/scratchpad/gate.lock timeout 3600 python3 ~/.agents/skills/dispatch/scripts/closeout.py gate docket-nwi.14 --gate 'nice -n 19 env CARGO_BUILD_JOBS=3 RUST_TEST_THREADS=3 scripts/gate.sh'`. Wrap long test runs in `timeout 600`.
- Report sent as `[docket-nwi.14 report] PATH`.
- After the final commit, record the listed gates for the paths you touched: `(cd "~/dev/utils/docket" && python3 ~/dev/utils/skills/skills/dispatch/scripts/closeout.py gate docket-nwi.14 --gate '<command>')`. Repeat `--gate` in order, one per command, no secrets. It runs in ~/dev/utils/slotholds. Report the exact command list and passing HEAD. If a gate fails, fix it and repeat at the new HEAD.

