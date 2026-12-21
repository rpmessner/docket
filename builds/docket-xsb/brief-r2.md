# Brief: docket-xsb

## This build
- Ticket: docket-xsb
- Coordinator: Herdr terminal t2j6
- Worktree: ~/dev/utils/xsbedge on feat/docket-xsb-question-borders
- Main checkout (ticket repo): ~/dev/utils/docket
- Build name (launch owner): xsbedge
- Base: 3dc6286fabc6f51c23a8a45165990188bb841be5
- Report: ~/dev/utils/docket/builds/docket-xsb/report-r2.md
- Test-session model: openai-codex/gpt-6.2-sol

## Goal
Build docket-xsb as the owner picked: Separate filled, so the question card's 'Ask for more evidence' and 'Not now' keep a visible edge in light.


## Read first
- `AGENTS.md`; `docket show docket-xsb` and `builds/docket-xsb/report.md` (the Separate filled pictures) in `~/dev/utils/docket`.


## Tickets
docket-xsb

## Skills
- `tdd`: pin each pictured state in a rendered window test before changing it.
- `ux-critique`: compare your after captures against the picked pictures.
- `code-review`, `verify-before-claiming`.


## Decisions already made
- The owner picked Separate filled on docket-q-8b1e62c510256939. Match the pictures in light and dark; dark must not change unless pictured.
- Use existing theme tokens; if a new token is needed, say why in report.md.


## Scope and boundaries
- Stay in this worktree and branch. Never push or open a pull request. Questions to the coordinator with hc send.
- The integration branch is `feat/docket-dnc.37.3-split-desk` (docket.toml work_branch), never main. When told the tip moved: `git fetch origin feat/docket-dnc.37.3-split-desk && git merge FETCH_HEAD`.


## Browser checks
None.


## Design
docket-xsb docket-q-8b1e62c510256939 9097628ab32509087d1a5f4be926f6de6042523dc5927f28d594f81f717210cd Separate filled


## Done when
- Final gate, after merging the integration tip, from the main checkout's root (the command reads your branch and doesn't touch the main checkout's files; gate.sh takes a machine-wide slot itself): `cd ~/dev/utils/docket && timeout 3600 python3 ~/.agents/skills/dispatch/scripts/closeout.py gate docket-xsb --gate 'nice -n 19 env CARGO_BUILD_JOBS=3 RUST_TEST_THREADS=3 scripts/gate.sh'`. Wrap long test runs in `timeout 600`.
- Report sent as `[docket-xsb report] PATH`.
- After the final commit, record the listed gates for the paths you touched: `(cd "~/dev/utils/docket" && python3 ~/dev/utils/skills/skills/dispatch/scripts/closeout.py gate docket-xsb --gate '<command>')`. Repeat `--gate` in order, one per command, no secrets. It runs in ~/dev/utils/xsbedge. Report the exact command list and passing HEAD. If a gate fails, fix it and repeat at the new HEAD.
