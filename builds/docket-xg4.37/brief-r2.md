# Brief: docket-xg4.37

## This build
- Ticket: docket-xg4.37
- Coordinator: Herdr terminal t2j6
- Worktree: ~/dev/utils/docket-xg4.37 on feat/docket-xg4.37-status-words
- Main checkout (ticket repo): ~/dev/utils/docket
- Build name (launch owner): statuswords
- Base: 671c40a015c4ab38f7aec37f91845e89d9dcfa1c
- Report: ~/dev/utils/docket/builds/docket-xg4.37/report.md
- Test-session model: openai-codex/gpt-6.2-sol

## Goal
Build docket-xg4.37 as picked (Use the agreed labels and progress): the All projects pull request bar says Mergeable instead of Ready; epic rows show progress ('3 of 9 done') and Blocked only when every open child is blocked; the epic's own reader uses the same progress instead of a raw status; the Machines and far-ticket remote summaries say Stuck for the ledger count. Match the picked pictures at 1198 dark and 658 light.


## Read first
- `AGENTS.md`; `docket show docket-xg4.37` in `~/dev/utils/docket`; the picked pictures in `~/dev/utils/docket-assets/docket-xg4.37/` (pr-mergeable, epic-row, epic-reader, machines-summary, far-summary); the design round's prototype, kept as branch archive/docket-xg4.37-status-rest, for reference only; xg4.24's merged status vocabulary (#440) and its shared marks.


## Tickets
docket-xg4.37

## Skills
- `tdd` on the window's status-label and epic-progress code.
- `ux-critique` on the after captures, `code-review`, `verify-before-claiming`.


## Decisions already made
- Out of scope: where a slot-waiting ticket sits (docket-xg4.37.1) and what the footer chip counts (docket-xg4.37.2). Those are separate builds.
- Progress counts closed children over all children, the same everywhere; Blocked shows only when every open child is blocked. Name the rule in one place and reuse it.
- Captures: before and after for each of the five changes at 1198 dark and 658 light, with made-up data in a scratch window on headless sway, and write evidence/manifest.json. Never capture or drive the owner's window.
- The cached origin ref is current at launch; builds can't fetch. The coordinator sends 'tip moved' when it changes. Don't ask. Gate: scripts/gate.sh. Write report.md with RED, GREEN, the captures and the gate, and send me its path.


## Scope and boundaries
- Stay in this worktree and branch. Never push or open a pull request. Questions to the coordinator with hc send.
- The integration branch is `feat/docket-dnc.37.3-split-desk` (docket.toml work_branch), never main. When told the tip moved: `git fetch origin feat/docket-dnc.37.3-split-desk && git merge FETCH_HEAD`.


## Browser checks
None.


## Design
docket-xg4.37 docket-q-79f2ed208fd13593 fa58775376f52cbbc0d589b04c6b6479412b579fef2640b2617829725821dc16 Use the agreed labels and progress


## Done when
- Final gate, after merging the integration tip, from the main checkout's root (the command reads your branch and doesn't touch the main checkout's files; gate.sh takes a machine-wide slot itself): `cd ~/dev/utils/docket && timeout 3600 python3 ~/.agents/skills/dispatch/scripts/closeout.py gate docket-xg4.37 --gate 'nice -n 19 env CARGO_BUILD_JOBS=3 RUST_TEST_THREADS=3 scripts/gate.sh'`. Wrap long test runs in `timeout 600`.
- Report sent as `[docket-xg4.37 report] PATH`.
- After the final commit, record the listed gates for the paths you touched: `(cd "~/dev/utils/docket" && python3 ~/dev/utils/skills/skills/dispatch/scripts/closeout.py gate docket-xg4.37 --gate '<command>')`. Repeat `--gate` in order, one per command, no secrets. It runs in ~/dev/utils/docket-xg4.37. Report the exact command list and passing HEAD. If a gate fails, fix it and repeat at the new HEAD.
