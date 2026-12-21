# Brief: docket-p9m.13

## This build
- Ticket: docket-p9m.13
- Coordinator: Herdr terminal t4d6
- Worktree: ~/dev/utils/docket-p9m.13 on feat/docket-p9m.13-pull-rows
- Main checkout (ticket repo): ~/dev/utils/docket
- Build name (launch owner): pullrows
- Base: 3abd2c9bd2920d79f2aa452cbf8727119356c74b
- Report: ~/dev/utils/docket/builds/docket-p9m.13/report-r3.md
- Test-session model: openai-codex/gpt-6.2-sol

## Goal
Build docket-p9m.13 as picked (Under the receipt): on the Pull requests screen a carried approval shows Approved with 'Approval carried from <commit>' under the Approved on Local receipt; an open blocker shows a red 'Merge blocked by ticket …' line under the status with Approve still available; a pull request into a release branch sits under Other target branches as 'Managed on GitHub' with no Approve. Match the picked pictures at 1198 dark and 658 light.


## This round

Your pull request conflicts with the integration branch feat/docket-dnc.37.3-split-desk, which has moved: 15 pull requests just merged (tip now 174e2cda), among them #459 (collision spec, docs), p9m.15 (carry checks), bzn (typed merge verdict), xsb, xg4.24/.25/.27/.28/.33/.34/.36, 3gh, 11u (write lock), p9m.14, p9m.17, ynu and nwi.27. The cached origin ref is current.

1. Merge origin/feat/docket-dnc.37.3-split-desk into your branch, with no rebase. Resolve each conflict by keeping both sides' intent. If a resolution needs a product decision, ask me before choosing.
2. Rerun your gates (scripts/gate.sh, plus any your report named). If the change is visual and the merge changed what your screens show, retake the after captures.
3. Update report.md with the merge commit, each conflict and how you resolved it, and the gate results at the new head. Send me its path. Don't push.

## Read first
- `AGENTS.md`; `docket show docket-p9m.13` in `~/dev/utils/docket`; docs/specs/merge-strategy.md decision 24 and its design pack; the picked pictures in `~/dev/utils/docket-assets/docket-p9m.13/` (carry-* under Under the receipt, blocker-release-* shared). The design round's prototype script is at /tmp/claude-1000/s/154433767668/scratchpad/archive-p9m.13/prototype-pull-states.py, for reference only. `docket pull show --json` now reports approval_carried with approved_head, blocked with blockers, and the typed and records-only reasons (#423, #429 merged).


## Tickets
docket-p9m.13

## Skills
- `tdd` on the window's pull request rows, driven by verdict fixtures.
- `ui-patterns` for the copy, `ux-critique` on the after captures, `code-review`, `verify-before-claiming`.


## Decisions already made
- Read the existing verdict; don't compute carries or blockers in the window. If the verdict lacks something the picture needs, stop and ask.
- Approve stays available on blocked rows; release-target rows have no Approve.
- Captures: before and after for carry, blocker and release at 1198 dark and 658 light, with made-up data in a scratch window on headless sway, and write evidence/manifest.json. Never capture or drive the owner's window.
- The cached origin ref is current at launch; builds can't fetch. The coordinator sends 'tip moved' when it changes. Don't ask. Gate: scripts/gate.sh. Write report.md with RED, GREEN, the captures and the gate, and send me its path.


## Scope and boundaries
- Stay in this worktree and branch. Never push or open a pull request. Questions to the coordinator with hc send.
- The integration branch is `feat/docket-dnc.37.3-split-desk` (docket.toml work_branch), never main. When told the tip moved: `git fetch origin feat/docket-dnc.37.3-split-desk && git merge FETCH_HEAD`.


## Browser checks
None.


## Design
docket-p9m.13 docket-q-3807f1e22b0dc785 7b4c5ce0b3418afb44b886df2d12bc7bed3f706a6246d8f290e1763f9d06bd48 Under the receipt as built

## Done when
- Final gate, after merging the integration tip, from the main checkout's root (the command reads your branch and doesn't touch the main checkout's files; gate.sh takes a machine-wide slot itself): `cd ~/dev/utils/docket && timeout 3600 python3 ~/.agents/skills/dispatch/scripts/closeout.py gate docket-p9m.13 --gate 'nice -n 19 env CARGO_BUILD_JOBS=3 RUST_TEST_THREADS=3 scripts/gate.sh'`. Wrap long test runs in `timeout 600`.
- Report sent as `[docket-p9m.13 report] PATH`.
- After the final commit, record the listed gates for the paths you touched: `(cd "~/dev/utils/docket" && python3 ~/dev/utils/skills/skills/dispatch/scripts/closeout.py gate docket-p9m.13 --gate '<command>')`. Repeat `--gate` in order, one per command, no secrets. It runs in ~/dev/utils/docket-p9m.13. Report the exact command list and passing HEAD. If a gate fails, fix it and repeat at the new HEAD.
