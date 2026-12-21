# Brief: docket-yz6

## This build
- Ticket: docket-yz6
- Coordinator: Herdr terminal t2j6
- Worktree: ~/dev/utils/holdmark on feat/docket-yz6-unreadable-hold
- Main checkout (ticket repo): ~/dev/utils/docket
- Build name (launch owner): holdmark
- Base: 9d4c274f6ca2c06c0f2a86c626ce7ad56c5a7cfc
- Report: ~/dev/utils/docket/builds/docket-yz6/report-r3.md
- Test-session model: openai-codex/gpt-6.2-sol

## Goal
Fix docket-yz6 as the owner picked: Ticket mark, so a hold the window can't read no longer fails the whole project: only that ticket shows in Blocked as 'Held · state unknown', its card says 'Hold unreadable', and the reader shows 'Update docket to read it.' under its title; everything else in the project loads normally.


## This round

Your pull request conflicts with the integration branch feat/docket-dnc.37.3-split-desk, which has moved: 15 pull requests just merged (tip now 671c40a0), among them p9m.15 (carry checks), bzn (typed merge verdict), xsb, xg4.24/.25/.27/.28/.33/.34/.36, 3gh, 11u (write lock), p9m.14, p9m.17, ynu and nwi.27. The cached origin ref is current.

1. Merge origin/feat/docket-dnc.37.3-split-desk into your branch, with no rebase. Resolve each conflict by keeping both sides' intent. If a resolution needs a product decision, ask me before choosing.
2. Rerun your gates (scripts/gate.sh, plus any your report named). If the change is visual and the merge changed what your screens show, retake the after captures.
3. Update report.md with the merge commit, each conflict and how you resolved it, and the gate results at the new head. Send me its path. Don't push.

## Read first
- `AGENTS.md`; `docket show docket-yz6` and `builds/docket-yz6/report.md` (the Ticket mark pictures, and its 'What happens today and what the build must preserve' section) in `~/dev/utils/docket`. Approved pictures: `~/dev/utils/docket-assets/docket-yz6/`.


## Tickets
docket-yz6

## Skills
- `tdd`: first a core test where one unreadable hold record fails the project load on the tip; then rendered window tests for the pictured states.
- `ux-critique`: compare your after captures against the picked pictures.
- `code-review`, `verify-before-claiming`.


## Decisions already made
- The owner picked Ticket mark on docket-q-97f275e5eab56c5f. Build only what's pictured; preserve everything the report lists under what the build must preserve.
- Unreadable means a hold record this docket can't parse (for example one with an unknown field). Never rewrite or delete it. The ready, capacity and stalled reads keep their other rows, as the report's preserve section says.
- The cached origin ref is current at launch; builds can't fetch. The coordinator sends 'tip moved' when it changes. Don't ask.
- For the PR, write builds/docket-yz6/evidence/manifest.json (change, before, after per approved change key) and capture before on the integration tip you last merged, after on your head, into builds/docket-yz6/evidence/compare/<key>/{before,after}.png, with 'Captured: <tip sha> <head sha>' in report.md.


## Scope and boundaries
- Stay in this worktree and branch. Never push or open a pull request. Questions to the coordinator with hc send.
- The integration branch is `feat/docket-dnc.37.3-split-desk` (docket.toml work_branch), never main. When told the tip moved: `git fetch origin feat/docket-dnc.37.3-split-desk && git merge FETCH_HEAD`.


## Browser checks
None.


## Design
docket-yz6 docket-q-97f275e5eab56c5f 9a889edb44237cbaf26103c5fc2a8e30b6998f9ab53f46a8c33f3a8bf2d92317 Ticket mark

## Done when
- Final gate, after merging the integration tip, from the main checkout's root (the command reads your branch and doesn't touch the main checkout's files; gate.sh takes a machine-wide slot itself): `cd ~/dev/utils/docket && timeout 3600 python3 ~/.agents/skills/dispatch/scripts/closeout.py gate docket-yz6 --gate 'nice -n 19 env CARGO_BUILD_JOBS=3 RUST_TEST_THREADS=3 scripts/gate.sh'`. Wrap long test runs in `timeout 600`.
- Report sent as `[docket-yz6 report] PATH`.
- After the final commit, record the listed gates for the paths you touched: `(cd "~/dev/utils/docket" && python3 ~/dev/utils/skills/skills/dispatch/scripts/closeout.py gate docket-yz6 --gate '<command>')`. Repeat `--gate` in order, one per command, no secrets. It runs in ~/dev/utils/holdmark. Report the exact command list and passing HEAD. If a gate fails, fix it and repeat at the new HEAD.
