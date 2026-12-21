# Brief: docket-663

## This build
- Ticket: docket-663
- Coordinator: Herdr terminal t4d6
- Worktree: ~/dev/utils/docket-663 on fix/docket-663-mac-tests
- Main checkout (ticket repo): ~/dev/utils/docket
- Build name (launch owner): mac663
- Base: 9d4c274f6ca2c06c0f2a86c626ce7ad56c5a7cfc
- Report: ~/dev/utils/docket/builds/docket-663/report-r3.md
- Test-session model: openai-codex/gpt-6.2-sol

## Goal
Fix docket-663: the pre-existing Mac-only failures at 9d4c274f (core jev records_outlive_the_go_mark_at_close; CLI commands.py capacity test FileExistsError on the TMPDIR docket folder; window chat::issue_chat, pairing collapse 41 vs 36 px, topbar pinned-tab arrow order, topbar '+2 more' count) so check.sh --full passes on the Mac as on Linux, by fixing the macOS difference each hits, never by loosening an assertion.


## This round
The work_mac run mac-663-9f3336ac (check.sh --full, made-up data) passed steps 1–6. The receipt fix works: 41/41. Four tests still fail on macOS only; Linux passes them. Make each pass on macOS without weakening it on Linux, and report the cause of each.

1. Step 7, `crates/docket-cli/tests/guard.rs:114` `guard_registry_paths_follow_the_registry_override_and_stay_absolute`: left `/private/var/folders/.../registry/projects.toml`, right `/var/folders/.../registry/projects.toml`. One side is canonicalized through macOS's /var → /private/var link. Fails alone too. Decide whether the product should canonicalize, or the test should compare canonical paths; ask me if it is a product decision.
2. Step 7, `crates/docket-cli/tests/slots.rs:808` `an_unreachable_coordinator_gets_no_notice_and_the_grant_stands`: left 0, right 1, status "running count unknown". Failed once in a --no-fail-fast run and wasn't rerun alone. Find out whether it's a Mac difference or a race.
3. Step 8, `crates/docket-window/src/input_tests/board_lanes/standalone.rs:109` `standalone_ticket_ids_use_the_monospace_ticket_style` ('658 docket-21m'): sampled Hsla{h 0.6081, s 0.7872, l 0.3686}, expected Hsla{h 0.6032, s 0.9187, l 0.7588}. Fails alone too.
4. Step 8, `crates/docket-window/src/input_tests/card_titles/responses.rs:145` `secondary_actions_at_rest`: 'Ask for more evidence' and 'Not now' have no button edge or fill. dark-1198 samples [30,30,46], expected [38,39,55]; light-1198 samples [239,241,245], expected edge [124,127,140] and fill [210,213,219]. Fails alone too.

No Mac access from here: the stand-ins (BSD tools, path links) are yours to build, as you did for `script`. For pixel tests, find the platform difference from the code (font metrics, scale or layout at that width), and say how confident you are. I'll send the new head to work_mac for one more run.

Then merge the cached origin integration ref if it moved, rerun the Linux gate with `--gate-timeout 5400`, update the report as report-r3.md, and send me its path and the head. Don't push.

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
