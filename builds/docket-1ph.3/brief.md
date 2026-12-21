# Brief: docket-1ph.3

## This build
- Ticket: docket-1ph.3
- Coordinator: Herdr terminal t4d6
- Worktree: ~/dev/utils/docket-1ph.3 on feat/docket-1ph.3-owner-ops
- Main checkout (ticket repo): ~/dev/utils/docket
- Build name (launch owner): ownerops
- Base: 3abd2c9bd2920d79f2aa452cbf8727119356c74b
- Report: ~/dev/utils/docket/builds/docket-1ph.3/report.md
- Test-session model: openai-codex/gpt-6.2-sol

## Goal
Build docket-1ph.3: move the window's answer-a-question, record-a-step-outcome and Approve-a-pull actions into one shared owner-operations seam that the window calls, with no change in behavior, so the phone inbox can't take a weaker path later.


## Read first
- `AGENTS.md`; `docket show docket-1ph.3` in `~/dev/utils/docket`; docs/specs/phone-inbox.md decision 1 and its design pack; the window's current answer, step-outcome and Approve paths and their tests.


## Tickets
docket-1ph.3

## Skills
- `codebase-design` for the seam (deep module, no UI coupling in core).
- `tdd`: existing tests are the contract and must pass unchanged; add seam-level tests.
- `code-review`, `verify-before-claiming`.


## Decisions already made
- No behavior change: policy, delivery, stale-record checks, receipt formats and the live checks Approve runs all stay as they are. Prove it with the existing window, question, step and pull receipt tests passing unchanged.
- Share the operation, not just its final disk write.
- The cached origin ref is current at launch; builds can't fetch. The coordinator sends 'tip moved' when it changes. Don't ask. Gate: scripts/gate.sh. Write report.md and send me its path.


## Scope and boundaries
- Stay in this worktree and branch. Never push or open a pull request. Questions to the coordinator with hc send.
- The integration branch is `feat/docket-dnc.37.3-split-desk` (docket.toml work_branch), never main. When told the tip moved: `git fetch origin feat/docket-dnc.37.3-split-desk && git merge FETCH_HEAD`.


## Browser checks
None.


## Design
None: nothing a user sees changes.


## Done when
- Final gate, after merging the integration tip, from the main checkout's root (the command reads your branch and doesn't touch the main checkout's files; gate.sh takes a machine-wide slot itself): `cd ~/dev/utils/docket && timeout 3600 python3 ~/.agents/skills/dispatch/scripts/closeout.py gate docket-1ph.3 --gate 'nice -n 19 env CARGO_BUILD_JOBS=3 RUST_TEST_THREADS=3 scripts/gate.sh'`. Wrap long test runs in `timeout 600`.
- Report sent as `[docket-1ph.3 report] PATH`.
- After the final commit, record the listed gates for the paths you touched: `(cd "~/dev/utils/docket" && python3 ~/dev/utils/skills/skills/dispatch/scripts/closeout.py gate docket-1ph.3 --gate '<command>')`. Repeat `--gate` in order, one per command, no secrets. It runs in ~/dev/utils/docket-1ph.3. Report the exact command list and passing HEAD. If a gate fails, fix it and repeat at the new HEAD.
