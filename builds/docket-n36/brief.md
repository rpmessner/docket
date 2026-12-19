# Brief: docket-n36

## This build
- Ticket: docket-n36
- Coordinator: Herdr terminal t2j6
- Worktree: ~/dev/utils/probetest on fix/docket-n36-probe-test-sandbox
- Main checkout (ticket repo): ~/dev/utils/docket
- Build name (launch owner): probetest
- Base: 38bc5f4544d40289f9d6d2d39dd9d5c4b22b5970
- Report: ~/dev/utils/docket/builds/docket-n36/report.md
- Test-session model: anthropic/claude-haiku-5-5

## Goal
tests/revision_probe.rs 'silent_window_adds_at_most_the_probe_bound' stops reading the real main checkout: it runs docket against its own sandboxed repo and question store. Exactly the ticket's How to check.


## Read first
- tickets/docket-n36.md
- crates/docket-cli/tests/revision_probe.rs
- how other CLI tests sandbox the repo, HOME and the git common dir (crates/docket-cli/tests/support or common helpers)
- AGENTS.md


## Tickets
docket-n36

## Skills
- tdd
- verify-before-claiming


## Decisions already made
- Test-only change; the probe's behaviour and bound stay the same.
- Prove isolation: the test passes with an empty, a malformed and a future-kind question store in the real checkout. Simulate the real checkout with a second temp repo whose store is broken; the test must not read it.
- If other tests in that file read outside a sandbox, fix them the same way and list them in the report.


## Scope and boundaries
- Stay in this worktree and branch. Never push or open a pull request. Questions to the coordinator with hc send.
- The integration branch is `feat/docket-dnc.37.3-split-desk` (docket.toml work_branch), never main. When told the tip moved: `git fetch origin feat/docket-dnc.37.3-split-desk && git merge FETCH_HEAD`.


## Browser checks
None.


## Design
None: nothing a user sees changes.


## Done when
- Final gate, run from the main checkout after merging the integration tip (gate.sh takes a machine-wide slot itself): `timeout 3600 python3 ~/.agents/skills/dispatch/scripts/closeout.py gate docket-n36 --gate 'nice -n 19 env CARGO_BUILD_JOBS=3 RUST_TEST_THREADS=3 scripts/gate.sh'`. Wrap long test runs in `timeout 600`.
- Report sent as `[docket-n36 report] PATH`.
- After the final commit, record the listed gates for the paths you touched: `(cd "~/dev/utils/docket" && python3 ~/dev/utils/skills/skills/dispatch/scripts/closeout.py gate docket-n36 --gate '<command>')`. Repeat `--gate` in order, one per command, no secrets. It runs in ~/dev/utils/probetest. Report the exact command list and passing HEAD. If a gate fails, fix it and repeat at the new HEAD.
