# Brief: docket-l4f

## Standing rules
- You are a build session. Your coordinator is the Claude Code session in Herdr terminal t1fx. Read `hc --skill` before driving terminals.
- Work only in ~/dev/utils/docket-marks on feat/docket-l4f-project-marks. One writer per worktree. Start no child agents unless this brief explicitly authorizes them. Authorized without asking: the fresh test sessions this brief requires, as read-only interactive pi (`hc run --bg`, `--tools read --no-mcp --no-skills --no-context-files --no-session`) labelled `scratch=1` and `ticket=docket-l4f`, at most five at a time. No other child sessions.
- Run one heavy command at a time (full suites, compiles, bundlers) under `nice -n 19`. Cap parallel jobs at about a quarter of the machine’s cores using the stack’s settings (e.g. `CARGO_BUILD_JOBS`, `RUST_TEST_THREADS`, `mix test --max-cases`, `-j`). Run focused tests while working, then the full gate once at the end.
- Never push, open a PR or merge. Commit policy: granular commits authorized here. The coordinator owns publication.
- Use only the ticket repo's offline ticket and document commands: `docket`, run in the main checkout ~/dev/utils/docket (see the `tickets` skill's Ticket tool rule). Never run a tracker's service verbs or start its units. Never run `docket question`, `docket hold`, `docket release` or `docket go` on the real repo from a build. Use a scratch repo for probes.
- Never run `hc` with `XDG_RUNTIME_DIR` changed.
- Start every terminal with `hc run --label ticket=docket-l4f --label scratch=1` so retire can find it in any space.
- Never stop or restart herdr-core or quit Herdr. Never interrupt or kill a terminal you did not start. Terminal removal belongs to the coordinator: stop your own test sessions with `hc kill`, one plain command per line, and list their addresses in the report. Send only to your coordinator or your own authorized children.
- If a guard refuses a command, read the refusal. If it states the accepted form, use that form; otherwise do not route around it in any form, and report the exact command and refusal. Run `git commit` as its own command with `git -C <literal path>`, never chained after `cd` or other commands.
- A question for Ryan goes to the coordinator: `hc send t1fx "[docket-l4f question] <question, options and recommendation>"`. Then wait for the answer in your own terminal; do not guess on anything that changes what gets built. Silence is not an answer.
- For `Design round: mockups only`, produce only `design-pack` views under ~/dev/utils/docket/builds/docket-l4f/ and throwaway prototype commits on this branch. Leave separate PNGs for every option in this worktree’s `.pi/design/TICKET/NAME/FILE.png`. Run `hc send t1fx "[docket-l4f images] <folder and proposed option/change names>"` for the coordinator to publish images only. Wait for the `pr-assets` commit. Report the folder, option → change mapping and each pinned URL on its own `Image: https://github.com/OWNER/REPO/blob/FULL_COMMIT/TICKET/NAME/FILE.png?raw=true` line in evidence order. No product build or Try it.
- If work would change what a user sees beyond the Design section, stop. Send the coordinator a question describing what would change. The coordinator marks the ticket and re-asks. Do not build it or change labels to bypass review.
- Write your report to ~/dev/utils/docket/builds/docket-l4f/report-r2.md, not inside this worktree. Then run `hc send t1fx "[docket-l4f report] ~/dev/utils/docket/builds/docket-l4f/report-r2.md"`.
- If a report or question send is refused or fails, stay in this turn. Retry the same plain `hc send` every 3 minutes until delivered or 20 retries (one hour). Check `hc read` first if delivery is uncertain. Never use `--force`: it can answer the coordinator's dialog.
- After an hour of failed retries, stop and report the blocker locally with the retained report path or question.
- If the coordinator re-announces its address, use that address for subsequent questions and reports.

## Goal
Build docket-l4f: every project name in the top bar and the project menu gets the coloured letter mark, whatever the number of projects: the shortcut buttons (more than five projects), the picker button naming the current project (both layouts) and each project row of the picker menu. The owner picked "Marks everywhere".


## Read first
- `AGENTS.md`; the ticket (`docket show docket-l4f` in the main checkout `~/dev/utils/docket`).
- The approved pictures: `~/dev/utils/docket-assets/docket-l4f/<change>/a.png` for rest-658, rest-1198, overflow-658, overflow-1198, menu-658, menu-1198 (the lower panel of each; the upper panel is the look before), and the mockup report `builds/docket-l4f/report.md` in the main checkout: it names every place that draws or lacks the mark and the measured shortcut counts. Its review says not to port the prototype's switches.


## Tickets
docket-l4f. Start with `docket update <id> --status in_progress` for each unclaimed ticket in ~/dev/utils/docket.
The coordinator creates new tickets in the main checkout and closes them after verification. Report discovered work rather than creating tickets here.

## Skills
- `tdd` with the headless window tests: with seven projects at 658 and 1198, each shortcut button, the picker button and each project row in the open menu contains the mark with the project's first letter (hit targets or bounds, as the existing `repo frame` tests do); "All projects" and the parked "Projects" fallback have no mark; with five or fewer projects the picker button gains the mark and the project buttons are unchanged; long names still shorten and nothing overflows the bar; the number of shortcuts that fit at both widths matches the mockup report's measurements or the difference is explained; "+N more need you" still appears when shortcuts do not fit.
- One source for "name with mark" used by all three surfaces rather than three copies; keep `Theme::mark` as the only mark.
- `verify-before-claiming` and `code-review` (Standards, Spec, Risk) before the report.
- Evidence: for each of the six change names, `before.png` (this worktree's base, same fixture and width) and `after.png`, offscreen with made-up projects, cropped to the top bar (and the menu where open), under `builds/docket-l4f/evidence/<change>/` in the main checkout; every file unique, none identical to a mockup, each at most 9,000,000 pixels. List every difference from the picked mockups in the report.

- `verify-before-claiming` before writing the report.
- `code-review` on your diff against b6527d180fd1ad76ffb6688e7f2aba1f57caf905: Standards then Spec (the tickets above), plus Risk for persistence, wire formats, public APIs, shared config or concurrency. Run axes in this session, without subagents. Fix Critical and Important findings, then re-run the gate.

## Decisions already made
- Owner picked "Marks everywhere" (docket-q-5de2de40d013db4f). Every mark is the one identity colour, as today.
- No mark on "All projects" or on the parked "Projects" fallback.
- Which projects get a shortcut, their order, counts and behaviour do not change.


## Scope and boundaries
- Allowed: `crates/docket-window/src/view/picker.rs`, `view/picker/shortcuts.rs`, `view.rs` only where the picker button is built, tests and capture fixtures, the spec line for the top bar if one describes the marks.
- Protected, do not change: lint tables, `guard/`, `scripts/`, `.github/`, `clippy.toml`, `deny.toml`, `rustfmt.toml`, `crates/docket-platform/tests/boundary.rs`, Cargo files.
- This is the owner's working desktop and other builds may be running. Heavy commands one at a time, `nice -n 19`, `CARGO_BUILD_JOBS=4`, `RUST_TEST_THREADS=4`. If picture-loading tests fail only during the full gate, rerun them alone before concluding anything. No ticket label on scratch terminals. Never drive, capture or close the owner's own window.
- Do not create, copy or edit ticket files. No push, no pull request, no ticket close. Questions to me with `hc send`.
- Before the final captures: merge `origin/feat/docket-dnc.37.3-split-desk` and commit, so the pictures compare the final base and head.


## Browser checks
None.

For a registered app, use `devserve`. It finds the app folder from anywhere in the worktree. If it lists several apps, choose the one under test. For user-facing work, start from this worktree with `DEVSERVE_OWNER=try-it-docket-l4f devserve up`; otherwise use the launch owner docket-marks. Confirm `devserve ls --json` shows this worktree and owner; report unit, URL, database and browser evidence. Report startup or ownership failure rather than improvising a server. For user-facing work, use `walkthrough` to write `builds/docket-l4f/walkthrough.json`, seed this preview and run `walkthrough record` against it. Leave the preview running for coordinator close-out; screenshots remain required.
For an unregistered app, use separate ports and a database unique to this worktree. Registration needs operator approval.

## Build loop
Send material blockers to the coordinator with `hc send`. Work until every done criterion holds. Hand off early only near the context limit (above about 85%), at a clean, green point, with a precise list of what remains; a table without its executor is not a stopping point. A partial report must say partial.

## Design
docket-l4f docket-q-5de2de40d013db4f 15bfd4a6c94dfa7252411d36ef9a1174e47b3a19820cad358939543792d7a3bf Marks everywhere


## Done when
- `scripts/gate.sh` exits 0, the worktree is clean, and the report (Try it, Evidence with the six pairs, differences from the mockups, review, Not verified, commits) is sent as `[docket-l4f report] PATH`.

## Report back
At the standing-rules report path: what changed, evidence, review findings per axis (fixed and open), remaining work, commit SHA(s) if any, and final gate output. Include a `## Try it` block for user-facing work: preview unit, owner and URL; walkthrough JSON path; seed commands with preview database settings; recording command, result and video path. Then send the report path as specified above.
