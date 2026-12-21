# Brief: docket-663

## This build
- Ticket: docket-663
- Coordinator: Herdr terminal t4d6
- Worktree: ~/dev/utils/docket-663 on fix/docket-663-mac-tests
- Main checkout (ticket repo): ~/dev/utils/docket
- Build name (launch owner): mac663
- Base: 9d4c274f6ca2c06c0f2a86c626ce7ad56c5a7cfc
- Report: ~/dev/utils/docket/builds/docket-663/report-r4.md
- Test-session model: openai-codex/gpt-6.2-sol

## Goal
Fix docket-663: the pre-existing Mac-only failures at 9d4c274f (core jev records_outlive_the_go_mark_at_close; CLI commands.py capacity test FileExistsError on the TMPDIR docket folder; window chat::issue_chat, pairing collapse 41 vs 36 px, topbar pinned-tab arrow order, topbar '+2 more' count) so check.sh --full passes on the Mac as on Linux, by fixing the macOS difference each hits, never by loosening an assertion.


## This round
The work_mac run mac-663-32070e9c (check.sh --full, made-up data, head 32070e9c with tip 174e2cda) passed steps 1–6. All four round-3 fixes hold. Four new tests fail on macOS only, and each fails again when run alone. They all come from code merged into the tip since round 2: #464 (pairing), #445 (timeline) and the xg4.32 scroll cue fix. Make each pass on macOS without weakening it on Linux, and report the cause of each.

1. Step 7 (368 passed, 1 failed), `crates/docket-cli/tests/pairing.rs:135` `far_pair_command_carries_two_window_consents_into_independent_stores`: 'exchanged contributions: Custom { kind: Unsupported, error: "Pairing exchange is not available" }'. Find what gates the exchange on macOS, whether that's intended (a platform without the transport) or a cfg/feature slip, and fix the gate or skip the test only on platforms where the product really lacks it. Ask me if that's a product decision.
2. Step 8, `crates/docket-window/src/input_tests/pane_pulls/timeline.rs:563` `painted_days_match_the_facts`: 'fill docket-dnc.37 0', left 7945520 (0x793D30), right 14988455 (0xE4B3A7).
3. Step 8, `timeline.rs:281` `quiet_timeline_paints_three_shapes_and_retains_exact_event_dates`: 'commit tile', left [24, 62, 130], right [183, 212, 255]. work_mac thinks left is the light-theme tile and right the dark one: the same system-palette leak as round 3's standalone test, so reuse that fix if it is.
4. Step 8, `crates/docket-window/src/input_tests/scroll_cue.rs:457` `overflowing_list_shows_bottom_handle_and_fitting_questions_shows_none`: 'fitting Questions (Dark) unexpectedly shows bottom handle at Bounds { origin: (784, 98), size: 407 × 565 }'. That is the xg4.32 viewport where max_offset settled at 1.5 px and u32 truncation showed the cue. With the Mac font, check whether the fix still holds or whether a sub-pixel overflow now reaches the cue another way. If the product shows a cue for a list that fits, that's a product bug: fix it.

Use the same stand-ins you built in round 3 (symlinked TMPDIR, real Mac hc preflight, light system palette, Mac snapshot font). Say how confident you are for each.

Then merge the cached origin integration ref if it moved, rerun the Linux gate with `--gate-timeout 5400`, write report-r4.md, and send me its path and the head. Don't push.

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
