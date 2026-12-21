# Brief: docket-663

## This build
- Ticket: docket-663
- Coordinator: Herdr terminal t2j6
- Worktree: ~/dev/utils/docket-663 on fix/docket-663-mac-tests
- Main checkout (ticket repo): ~/dev/utils/docket
- Build name (launch owner): mac663
- Base: 9d4c274f6ca2c06c0f2a86c626ce7ad56c5a7cfc
- Report: ~/dev/utils/docket/builds/docket-663/report.md
- Test-session model: openai-codex/gpt-6.2-sol

## Goal
Fix docket-663: the pre-existing Mac-only failures at 9d4c274f (core jev records_outlive_the_go_mark_at_close; CLI commands.py capacity test FileExistsError on the TMPDIR docket folder; window chat::issue_chat, pairing collapse 41 vs 36 px, topbar pinned-tab arrow order, topbar '+2 more' count) so check.sh --full passes on the Mac as on Linux, by fixing the macOS difference each hits, never by loosening an assertion.


## Read first
- `AGENTS.md`; `docket show docket-663` in `~/dev/utils/docket`; the failing tests named in the ticket and the code they exercise; `scripts/check.sh`. macOS differences to suspect: TMPDIR under /var/folders and its /private symlink (canonical vs raw paths), per-process TMPDIR reuse, default font metrics, filesystem readdir order and case-insensitivity.


## Tickets
docket-663

## Skills
- `diagnosing-bugs`: reproduce each on Linux by simulating the Mac condition (a symlinked TMPDIR, a case-insensitive or differently ordered listing, the Mac font metric) before fixing; where you can't, say so and name the hypothesis.
- `tdd`: a Linux-runnable test that fails without the fix where possible.
- `code-review`, `verify-before-claiming`.


## Decisions already made
- You cannot run on the Mac. When you have a fix, commit it and send me the head SHA plus the exact test commands to run; I ask the work_mac docket session for the check and send you the result. Never contact work_mac yourself.
- Fix product code if the failure is a real Mac bug users would hit; fix test setup only if the difference is test-only. Say which for each.
- The cached origin ref is current at launch; builds can't fetch. The coordinator sends 'tip moved' when it changes. Don't ask. Gate: scripts/gate.sh. Write report.md with each failure's cause, fix, the Linux evidence and the gate, and send me its path.


## Scope and boundaries
- Stay in this worktree and branch. Never push or open a pull request. Questions to the coordinator with hc send.
- The integration branch is `feat/docket-dnc.37.3-split-desk` (docket.toml work_branch), never main. When told the tip moved: `git fetch origin feat/docket-dnc.37.3-split-desk && git merge FETCH_HEAD`.


## Browser checks
None.


## Design
None: nothing a user sees changes.


## Done when
- Final gate, after merging the integration tip, from the main checkout's root (the command reads your branch and doesn't touch the main checkout's files; gate.sh takes a machine-wide slot itself): `cd ~/dev/utils/docket && timeout 3600 python3 ~/.agents/skills/dispatch/scripts/closeout.py gate docket-663 --gate 'nice -n 19 env CARGO_BUILD_JOBS=3 RUST_TEST_THREADS=3 scripts/gate.sh'`. Wrap long test runs in `timeout 600`.
- Report sent as `[docket-663 report] PATH`.
- After the final commit, record the listed gates for the paths you touched: `(cd "~/dev/utils/docket" && python3 ~/dev/utils/skills/skills/dispatch/scripts/closeout.py gate docket-663 --gate '<command>')`. Repeat `--gate` in order, one per command, no secrets. It runs in ~/dev/utils/docket-663. Report the exact command list and passing HEAD. If a gate fails, fix it and repeat at the new HEAD.
