# Brief: docket-663

## This build
- Ticket: docket-663
- Coordinator: Herdr terminal t2j6
- Worktree: ~/dev/utils/docket-663 on fix/docket-663-mac-tests
- Main checkout (ticket repo): ~/dev/utils/docket
- Build name (launch owner): mac663
- Base: 9d4c274f6ca2c06c0f2a86c626ce7ad56c5a7cfc
- Report: ~/dev/utils/docket/builds/docket-663/report-r2.md
- Test-session model: openai-codex/gpt-6.2-sol

## Goal
Fix docket-663: the pre-existing Mac-only failures at 9d4c274f (core jev records_outlive_the_go_mark_at_close; CLI commands.py capacity test FileExistsError on the TMPDIR docket folder; window chat::issue_chat, pairing collapse 41 vs 36 px, topbar pinned-tab arrow order, topbar '+2 more' count) so check.sh --full passes on the Mac as on Linux, by fixing the macOS difference each hits, never by loosening an assertion.


## This round

Mac check mac-663-2ce1ad4f (head 2ce1ad4f, before your tip merge) ran check.sh --full:

- Steps 1–6 and 8 passed. All four window failures and the core and CLI failures from the ticket are fixed on the Mac.
- Step 7 (CLI tests without the window) failed: receipt.rs passed 21 and failed 6. All six panic at crates/docket-cli/tests/receipt.rs:708:9 (`assert!(output.status.success())`), with stderr `script: illegal option -- c / usage: script [-aeFkpqr] [-t time] [file [command ...]]`.

The helper there runs util-linux `script -qec <cmd> /dev/null`. macOS BSD `script` has no `-c`; the BSD form is `script -q /dev/null <cmd...>`. The helper came from d551ee4a (docket-nu9) and is already at 9d4c274f; the earlier Mac check stopped before reaching it. The failing tests:

- an_open_foreign_blocker_blocks_an_approved_pull_until_it_closes
- a_clean_tip_merge_carries_the_approval_and_names_the_approved_head
- missing_work_branch_ref_refuses_recorded_url_and_keeps_build_branches
- records_only_pull_merges_into_the_work_branch_without_approve
- unresolved_work_branch_refuses_with_the_resolution_error
- work_branch_project_approves_only_recorded_pulls_into_it

1. Make the pseudo-terminal helper work with both util-linux and BSD `script`, choosing by the platform or the tool's behavior. Keep what the tests assert unchanged. If a pseudo-terminal crate or helper the repo already uses fits better, say which one you chose.
2. Prove it on Linux. Show the util-linux path still passes. Exercise the BSD argument form if you can, for example with a fake `script` on PATH that rejects `-c`.
3. Merge the cached tip (now 3abd2c9b, docs only). Rerun the gate, commit, update report.md (its Mac section included) and send me the head SHA. I'll push it and request the Mac run. Don't push.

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
