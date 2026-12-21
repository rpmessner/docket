# Brief: docket-6wr

## This build
- Ticket: docket-6wr
- Coordinator: Herdr terminal t2j6
- Worktree: ~/dev/utils/docket-pairbuild on feat/docket-6wr-pair-screens
- Main checkout (ticket repo): ~/dev/utils/docket
- Build name (launch owner): docket-pairbuild
- Base: 273a7b1e40c8d3fb3507616b6f4764cd74281c4b
- Report: ~/dev/utils/docket/builds/docket-6wr/report-r3.md
- Test-session model: anthropic/claude-opus-5-5

## Goal
Finish docket-6wr: pairing as a centered sheet, already built at HEAD 3a91024e on feat/docket-6wr-pair-screens. Apply the owner's second pick for the Pairing button and make the gate pass.

This round, from the previous session's handoff:

The previous session ran out of context at HEAD 3a91024e, with a clean worktree. The gate fails on nine topbar and projects tests, all caused by the width of the Pairing button.

Owner picks in force:
- The Centered sheet for the pairing screens (docket-q-8eec9a59241cf01d) is already built. Keep it.
- "Collapse to icon" for the Pairing button (docket-q-238ab94e4228bfdc, option A). The approved picture A shows the icon at 1198 with many projects. The button shows words only when they fit without taking width another top-bar control needs. Otherwise it shows the arrows icon, with the waiting badge beside it. Measured: words 68 px, icon 36 px, plus an 8 px gap.

Known facts: the +N more chip (view/picker/shortcuts.rs ~418-457) opens the picker with the hidden projects.

Do now, in order:
1. Tests 1-4 (projects::narrow_project_badges, projects::project_marks_leave_room_for_overflow_and_shorten_long_names, topbar::all_projects_chip_is_pinned_first_with_divider_and_stable_coordinates, topbar::selected_in_place): add a test that opens the +N more chip and checks that each project or mark these tests name is listed there and opens. If one isn't, fix the product. Only then change the name each test expects to one that still fits. Keep every other assertion, including the pinned chip's exact coordinates in the third test. Write each change down.
2. Tests 5-8 (topbar::arrows_change_project_and_tab_reaches_picker, topbar::arrows_traverse_pinned_all_projects_tab, topbar::request_button_fits_with_many_projects_and_opens_by_keyboard, topbar::six_waiting_projects_keep_the_last_selection): reproduce each at its failing width by printing the bounds of the focused tab, the request buttons and the pinned All projects chip, with and without the reservation. Find the real cause and fix it in the product. Don't change these four tests.
3. The reservation must not clip the request button's right border at 1198. The last capture showed it clipped.
4. Recapture the seven sheet after-views, plus bar-1198-dark and bar-658-light with the request open. Retake every before at f538a2dc. Update evidence/manifest.json so every view has a before and after.
5. Run the locked gate. Report with a table of every test whose expectation changed and why.

Stop and ask only if a behaviour test can't pass without being changed.


## This round
- No code change. Publish refused: the final comparison must be captured against the current integration tip.
- Merge `origin/feat/docket-dnc.37.3-split-desk` (the current tip) into your branch.
- Retake the two top-bar pairs only, `docket-6wr/bar-1198-dark` and `docket-6wr/bar-658-light` (before at the tip, after at your head), with the same names as `builds/docket-6wr/evidence/manifest.json`. The publish checks only the picked option's changes. The seven sheet views stay listed in `evidence/manifest-all-views.json`; leave those files alone.
- Under Evidence in your report, add `Captured: <tip SHA> <your head SHA>`.
- Run the final gate from the main checkout's root (it reads your branch and doesn't touch that checkout's files): `cd ~/dev/utils/docket && timeout 3600 python3 ~/.agents/skills/dispatch/scripts/closeout.py gate docket-6wr --gate 'nice -n 19 env CARGO_BUILD_JOBS=3 RUST_TEST_THREADS=3 scripts/gate.sh'`, then report.

## Read first
- `AGENTS.md`; in the main checkout `~/dev/utils/docket`: `docket show docket-6wr`, `docket question show docket-q-8eec9a59241cf01d` and `docket question show docket-q-238ab94e4228bfdc`.
- `builds/docket-6wr/report.md`, `builds/docket-6wr/evidence/manifest.json`, and the latest gate failure log `builds/docket-6wr/gate-fail-8.log`.
- `docs/specs/visual-system.md`; the top bar, project header and picker code in `crates/docket-window` (`view/picker/shortcuts.rs` ~418-457).


## Tickets
docket-6wr

## Skills
- `diagnosing-bugs` for tests 5-8: reproduce with bounds dumps before changing code.
- `tdd` at the window seam (`input_tests`, `Request::Shot`).
- `ux-critique` on your captures against the approved pictures; `code-review`, `verify-before-claiming`.

- `verify-before-claiming` before writing the report.
- `code-review` on your diff against 273a7b1e40c8d3fb3507616b6f4764cd74281c4b: Standards then Spec (the tickets above), plus Risk for persistence, wire formats, public APIs, shared config or concurrency. Run axes in this session, without subagents. Fix Critical and Important findings before the final gate.

## Decisions already made
- Owner picks in force: 'Centered sheet' (docket-q-8eec9a59241cf01d, built; keep it) and 'Collapse to icon' (docket-q-238ab94e4228bfdc).
- The protocol is unchanged (docket-vbl). Security copy stays as pictured. While the rule 1 gate is closed, Pair shows the Setup state.
- Real input in E2E runs only on a headless sway with its own XDG dirs, never on the shared desktop.


## Scope and boundaries
- Worktree ~/dev/utils/docket-pairbuild, branch feat/docket-6wr-pair-screens. Continue from HEAD 3a91024e. Never push or open a pull request.
- Send questions as `[docket-6wr question] ...` with `hc send t2j6`. If a guard blocks a command, ask me.


## Browser checks
None.

For a registered app, use `devserve`. It finds the app folder from anywhere in the worktree. If it lists several apps, choose the one under test. For user-facing work, start from this worktree with `DEVSERVE_OWNER=try-it-docket-6wr devserve up`; otherwise use the launch owner docket-pairbuild. Confirm `devserve ls --json` shows this worktree and owner; report unit, URL, database and browser evidence. Report startup or ownership failure rather than improvising a server. For user-facing work, use `walkthrough` to write `builds/docket-6wr/walkthrough.json`, seed this preview and run `walkthrough record` against it. Leave the preview running for coordinator close-out; screenshots remain required.
For an unregistered app, use separate ports and a database unique to this worktree. Registration needs operator approval.

## Design
docket-6wr docket-q-238ab94e4228bfdc 0a32e73d44797dd5b0638bdaf9098109ff066f71335dc7decd5c8e5ae3f68220 Collapse to icon

## Done when
- Final gate under the shared lock, run from the main checkout: `flock /tmp/claude-1000/s/154433767668/scratchpad/gate.lock timeout 3600 python3 ~/.agents/skills/dispatch/scripts/closeout.py gate docket-6wr --gate 'nice -n 19 env CARGO_BUILD_JOBS=3 RUST_TEST_THREADS=3 scripts/gate.sh'`. Wrap long test runs in `timeout 600`.
- Report sent as `[docket-6wr report] PATH`.
- After the final commit, record the listed gates for the paths you touched: `(cd "~/dev/utils/docket" && python3 ~/dev/utils/skills/skills/dispatch/scripts/closeout.py gate docket-6wr --gate '<command>')`. Repeat `--gate` in order, one per command, no secrets. It runs in ~/dev/utils/docket-pairbuild. Report the exact command list and passing HEAD. If a gate fails, fix it and repeat at the new HEAD.

