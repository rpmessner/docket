# Brief: docket-nwi.31

## This build
- Ticket: docket-nwi.31
- Coordinator: Herdr terminal t4d6
- Worktree: ~/dev/utils/docket-nwi.31 on fix/docket-nwi.31-test-notices
- Main checkout (ticket repo): ~/dev/utils/docket
- Build name (launch owner): noticeleak
- Base: 40833877aa09603d4933ec455ff2bb578aa23583
- Report: ~/dev/utils/docket/builds/docket-nwi.31/report.md
- Test-session model: openai-codex/gpt-6.2-sol

## Goal
Build docket-nwi.31: no test can send a notice to a real Herdr terminal. Find the path the 2026-12-20 app-1 slot notices took to the live global coordinator, close it, and add a guard so any test send outside a fake fails loudly.


## Read first
- `AGENTS.md`; `docket show docket-nwi.31` in `~/dev/utils/docket`.
- Lead: both batches (about 18:30 and 18:34 EST) came while docket-p9m.19.6's worktree (`~/dev/utils/docket-p9m.19.6`, branch feat/docket-p9m.19.6-capacity-snapshots, stacked on #470) ran `cargo test --workspace` with the real XDG_RUNTIME_DIR. That build (t531) is looking at its own tests; it may find the test first. Read its branch read-only; don't edit its worktree.
- How slot notices are sent (crates/docket-core/src/coordinator.rs and the capacity grant path) and how tests fake hc and Herdr today.


## Tickets
docket-nwi.31

## Skills
- `diagnosing-bugs`: reproduce in isolation: run the suspect tests with a recording hc first on PATH and a scratch XDG_RUNTIME_DIR, and log every send that would leave the scratch runtime. Never reproduce against the real Herdr.
- `tdd`: a test that fails when a notice send isn't routed to a fake.
- `code-review`, `verify-before-claiming`.


## Decisions already made
- Fix the production seam if it's at fault (for example capacity reads that notify coordinators without an injectable notifier), and the test setup if that's at fault. The guard should be structural (tests can't resolve the real socket or hc), not a convention.
- If the culprit is only in p9m.19.6's unmerged branch, say so; still add the guard on the integration base so it can't recur.
- Nothing a user sees changes. The cached origin ref is current at launch; builds can't fetch. Gate: scripts/gate.sh through closeout gate with --gate-timeout 5400 and outer timeout 6000; run it with a scratch XDG_RUNTIME_DIR if your diagnosis shows the gate itself can leak. Write report.md and send me its path.


## Scope and boundaries
- Stay in this worktree and branch. Never push or open a pull request. Questions to the coordinator with hc send.
- The integration branch is `feat/docket-dnc.37.3-split-desk` (docket.toml work_branch), never main. When told the tip moved: `git fetch origin feat/docket-dnc.37.3-split-desk && git merge FETCH_HEAD`.


## Browser checks
None.


## Design
None: nothing a user sees changes.


## Done when
- Final gate, after merging the integration tip, from the main checkout's root (the command reads your branch and doesn't touch the main checkout's files; gate.sh takes a machine-wide slot itself): `cd ~/dev/utils/docket && timeout 3600 python3 ~/.agents/skills/dispatch/scripts/closeout.py gate docket-nwi.31 --gate 'nice -n 19 env CARGO_BUILD_JOBS=3 RUST_TEST_THREADS=3 scripts/gate.sh'`. Wrap long test runs in `timeout 600`.
- Report sent as `[docket-nwi.31 report] PATH`.
- After the final commit, record the listed gates for the paths you touched: `(cd "~/dev/utils/docket" && python3 ~/dev/utils/skills/skills/dispatch/scripts/closeout.py gate docket-nwi.31 --gate '<command>')`. Repeat `--gate` in order, one per command, no secrets. It runs in ~/dev/utils/docket-nwi.31. Report the exact command list and passing HEAD. If a gate fails, fix it and repeat at the new HEAD.
