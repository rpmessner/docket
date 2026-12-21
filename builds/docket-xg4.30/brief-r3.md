# Brief: docket-xg4.30

## This build
- Ticket: docket-xg4.30
- Coordinator: Herdr terminal t2j6
- Worktree: ~/dev/utils/quietbars on feat/docket-xg4.30-quiet-bars
- Main checkout (ticket repo): ~/dev/utils/docket
- Build name (launch owner): quietbars
- Base: 9d4c274f6ca2c06c0f2a86c626ce7ad56c5a7cfc
- Report: ~/dev/utils/docket/builds/docket-xg4.30/report-r3.md
- Test-session model: openai-codex/gpt-6.2-sol

## Goal
Build docket-xg4.30 as the owner picked: Quiet bars, so Timeline titles align, the header is one line, and day cells show three states, with short No activity bars leaving room for commits and dots.


## This round

Your pull request conflicts with the integration branch feat/docket-dnc.37.3-split-desk, which has moved: 15 pull requests just merged (tip now 671c40a0), among them p9m.15 (carry checks), bzn (typed merge verdict), xsb, xg4.24/.25/.27/.28/.33/.34/.36, 3gh, 11u (write lock), p9m.14, p9m.17, ynu and nwi.27. The cached origin ref is current.

1. Merge origin/feat/docket-dnc.37.3-split-desk into your branch, with no rebase. Resolve each conflict by keeping both sides' intent. If a resolution needs a product decision, ask me before choosing.
2. Rerun your gates (scripts/gate.sh, plus any your report named). If the change is visual and the merge changed what your screens show, retake the after captures.
3. Update report.md with the merge commit, each conflict and how you resolved it, and the gate results at the new head. Send me its path. Don't push.

## Read first
- `AGENTS.md`; `docket show docket-xg4.30` and `builds/docket-xg4.30/report.md` (the Quiet bars pictures and every pictured state) in `~/dev/utils/docket`. Approved pictures: `~/dev/utils/docket-assets/docket-xg4.30/`.


## Tickets
docket-xg4.30

## Skills
- `tdd`: pin each pictured state in a rendered window test first, failing on the tip.
- `ux-critique`: compare your after captures against the picked pictures.
- `code-review`, `verify-before-claiming`.


## Decisions already made
- The owner picked Quiet bars on docket-q-3ca773120ed7adda. Build only what's pictured; anything else stays as it is and goes in report.md's open list.
- The cached origin ref is current at launch; builds can't fetch. The coordinator sends 'tip moved' when it changes. Don't ask.
- xg4.24 (#440, unmerged) changes Timeline row status marks and keeps closed epics hidden; don't touch marks or which rows show.
- Close-out needs a before and after picture per approved change and docket's PR allows 16 pictures; if the question has more than 8 changes, say so before capturing.
- For the PR, capture before/after pairs per approved change key: before on the integration tip you last merged, after on your head, into builds/docket-xg4.30/evidence/compare/<key>/{before,after}.png, with 'Captured: <tip sha> <head sha>' in report.md.


## Scope and boundaries
- Stay in this worktree and branch. Never push or open a pull request. Questions to the coordinator with hc send.
- The integration branch is `feat/docket-dnc.37.3-split-desk` (docket.toml work_branch), never main. When told the tip moved: `git fetch origin feat/docket-dnc.37.3-split-desk && git merge FETCH_HEAD`.


## Browser checks
None.


## Design
docket-xg4.30 docket-q-3ca773120ed7adda e9af42153497f3f666e8d10d23d87d361bf162318ebab093dadf98f5f477d513 Quiet bars

## Done when
- Final gate, after merging the integration tip, from the main checkout's root (the command reads your branch and doesn't touch the main checkout's files; gate.sh takes a machine-wide slot itself): `cd ~/dev/utils/docket && timeout 3600 python3 ~/.agents/skills/dispatch/scripts/closeout.py gate docket-xg4.30 --gate 'nice -n 19 env CARGO_BUILD_JOBS=3 RUST_TEST_THREADS=3 scripts/gate.sh'`. Wrap long test runs in `timeout 600`.
- Report sent as `[docket-xg4.30 report] PATH`.
- After the final commit, record the listed gates for the paths you touched: `(cd "~/dev/utils/docket" && python3 ~/dev/utils/skills/skills/dispatch/scripts/closeout.py gate docket-xg4.30 --gate '<command>')`. Repeat `--gate` in order, one per command, no secrets. It runs in ~/dev/utils/quietbars. Report the exact command list and passing HEAD. If a gate fails, fix it and repeat at the new HEAD.
