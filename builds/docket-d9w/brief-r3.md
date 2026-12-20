# Brief: docket-d9w

## This build
- Ticket: docket-d9w
- Coordinator: Herdr terminal t4d6
- Worktree: ~/dev/utils/needsyou on feat/docket-d9w-needs-you
- Main checkout (ticket repo): ~/dev/utils/docket
- Build name (launch owner): needsyou
- Base: 9d4c274f6ca2c06c0f2a86c626ce7ad56c5a7cfc
- Report: ~/dev/utils/docket/builds/docket-d9w/report-r3.md
- Test-session model: openai-codex/gpt-6.2-sol

## Goal
Build docket-d9w as the owner picked: Needs you, so Inbox and Work approvals merge into one Needs you tab that shows every waiting decision at a glance, without choosing a lane, opening a section, or giving half the window to a reader.


## This round

Your pull request conflicts with the integration branch feat/docket-dnc.37.3-split-desk, which has moved: 15 pull requests just merged (tip now 3abd2c9b), among them #459 (collision spec, docs), p9m.15 (carry checks), bzn (typed merge verdict), xsb, xg4.24/.25/.27/.28/.33/.34/.36, 3gh, 11u (write lock), p9m.14, p9m.17, ynu and nwi.27. The cached origin ref is current.

1. Merge origin/feat/docket-dnc.37.3-split-desk into your branch, with no rebase. Resolve each conflict by keeping both sides' intent. If a resolution needs a product decision, ask me before choosing.
2. Rerun your gates (scripts/gate.sh, plus any your report named). If the change is visual and the merge changed what your screens show, retake the after captures.
3. Update report.md with the merge commit, each conflict and how you resolved it, and the gate results at the new head. Send me its path. Don't push.

## Read first
- `AGENTS.md`; `docket show docket-d9w` and `builds/docket-d9w/report.md` (the Needs you pictures, every pictured state including done, and the note that the header and footer in the pictures are stand-ins) in `~/dev/utils/docket`. Approved pictures: `~/dev/utils/docket-assets/docket-d9w/`.


## Tickets
docket-d9w

## Skills
- `tdd`: rendered window tests for each pictured state first, failing on the tip.
- `ux-critique`: compare your after captures against the picked pictures.
- `code-review`, `verify-before-claiming`.


## Decisions already made
- The owner picked Needs you on docket-q-0921b3b7952c1a92. Build only what's pictured; the pictured header and footer are stand-ins, so keep the real Shell's. Anything else stays as it is and goes in report.md's open list.
- Every action that works today from Inbox or Work approvals (approve, Go, answer, open, chat) must still work from Needs you; nothing waiting may become unreachable.
- xg4.27 (Withdrawn in Answered), 3gh (Map section in Work approvals) and 2tn (Results counts) are building against these tabs. Keep the Answered and Results tabs; carry 3gh's Map section and 2tn's counting over if they've merged when you rebase, and say in report.md which you saw.
- The cached origin ref is current at launch; builds can't fetch. The coordinator sends 'tip moved' when it changes. Don't ask.
- For the PR, write builds/docket-d9w/evidence/manifest.json (change, before, after per approved change key: compact-light, done-dark, wide-dark), and capture before on the integration tip you last merged, after on your head, into builds/docket-d9w/evidence/compare/<key>/{before,after}.png, with 'Captured: <tip sha> <head sha>' in report.md.


## Scope and boundaries
- Stay in this worktree and branch. Never push or open a pull request. Questions to the coordinator with hc send.
- The integration branch is `feat/docket-dnc.37.3-split-desk` (docket.toml work_branch), never main. When told the tip moved: `git fetch origin feat/docket-dnc.37.3-split-desk && git merge FETCH_HEAD`.


## Browser checks
None.


## Design
docket-d9w docket-q-0921b3b7952c1a92 730b281b40fc8420c9dd22c83116ebcca604829655ba2da2f0e1dc3d90f9d305 Needs you

## Done when
- Final gate, after merging the integration tip, from the main checkout's root (the command reads your branch and doesn't touch the main checkout's files; gate.sh takes a machine-wide slot itself): `cd ~/dev/utils/docket && timeout 3600 python3 ~/.agents/skills/dispatch/scripts/closeout.py gate docket-d9w --gate 'nice -n 19 env CARGO_BUILD_JOBS=3 RUST_TEST_THREADS=3 scripts/gate.sh'`. Wrap long test runs in `timeout 600`.
- Report sent as `[docket-d9w report] PATH`.
- After the final commit, record the listed gates for the paths you touched: `(cd "~/dev/utils/docket" && python3 ~/dev/utils/skills/skills/dispatch/scripts/closeout.py gate docket-d9w --gate '<command>')`. Repeat `--gate` in order, one per command, no secrets. It runs in ~/dev/utils/needsyou. Report the exact command list and passing HEAD. If a gate fails, fix it and repeat at the new HEAD.
