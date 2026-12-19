# Brief: docket-qy5

## Standing rules
- You are a build session. Your coordinator is the Claude Code session in Herdr terminal t1fx. Read `hc --skill` before driving terminals.
- Work only in ~/dev/utils/docket-stepbox on feat/docket-qy5-step-checkbox. One writer per worktree. Start no child agents unless this brief explicitly authorizes them. Authorized without asking: the fresh test sessions this brief requires, as read-only interactive pi (`hc run --bg`, `--tools read --no-mcp --no-skills --no-context-files --no-session`) labelled `scratch=1` and `ticket=docket-qy5`, at most five at a time. No other child sessions.
- Run one heavy command at a time (full suites, compiles, bundlers) under `nice -n 19`. Cap parallel jobs at about a quarter of the machine’s cores using the stack’s settings (e.g. `CARGO_BUILD_JOBS`, `RUST_TEST_THREADS`, `mix test --max-cases`, `-j`). Run focused tests while working, then the full gate once at the end.
- Never push, open a PR or merge. Commit policy: granular commits authorized here. The coordinator owns publication.
- Use only the ticket repo's offline ticket and document commands: `docket`, run in the main checkout ~/dev/utils/docket (see the `tickets` skill's Ticket tool rule). Never run a tracker's service verbs or start its units. Never run `docket question`, `docket hold`, `docket release` or `docket go` on the real repo from a build. Use a scratch repo for probes.
- Never run `hc` with `XDG_RUNTIME_DIR` changed.
- Start every terminal with `hc run --label ticket=docket-qy5 --label scratch=1` so retire can find it in any space.
- Never stop or restart herdr-core or quit Herdr. Never interrupt or kill a terminal you did not start. Terminal removal belongs to the coordinator: stop your own test sessions with `hc kill`, one plain command per line, and list their addresses in the report. Send only to your coordinator or your own authorized children.
- If a guard refuses a command, read the refusal. If it states the accepted form, use that form; otherwise do not route around it in any form, and report the exact command and refusal. Run `git commit` as its own command with `git -C <literal path>`, never chained after `cd` or other commands.
- A question for Ryan goes to the coordinator: `hc send t1fx "[docket-qy5 question] <question, options and recommendation>"`. Then wait for the answer in your own terminal; do not guess on anything that changes what gets built. Silence is not an answer.
- For `Design round: mockups only`, produce only `design-pack` views under ~/dev/utils/docket/builds/docket-qy5/ and throwaway prototype commits on this branch. Leave separate PNGs for every option in this worktree’s `.pi/design/TICKET/NAME/FILE.png`. Run `hc send t1fx "[docket-qy5 images] <folder and proposed option/change names>"` for the coordinator to publish images only. Wait for the `pr-assets` commit. Report the folder, option → change mapping and each pinned URL on its own `Image: https://github.com/OWNER/REPO/blob/FULL_COMMIT/TICKET/NAME/FILE.png?raw=true` line in evidence order. No product build or Try it.
- If work would change what a user sees beyond the Design section, stop. Send the coordinator a question describing what would change. The coordinator marks the ticket and re-asks. Do not build it or change labels to bypass review.
- Write your report to ~/dev/utils/docket/builds/docket-qy5/report-r2.md, not inside this worktree. Then run `hc send t1fx "[docket-qy5 report] ~/dev/utils/docket/builds/docket-qy5/report-r2.md"`.
- If a report or question send is refused or fails, stay in this turn. Retry the same plain `hc send` every 3 minutes until delivered or 20 retries (one hour). Check `hc read` first if delivery is uncertain. Never use `--force`: it can answer the coordinator's dialog.
- After an hour of failed retries, stop and report the blocker locally with the retained report path or question.
- If the coordinator re-announces its address, use that address for subsequent questions and reports.

## Goal
Build docket-qy5: the empty square in front of an open step in Your steps becomes a real checkbox that marks the step done when clicked, exactly as the Done button does. The owner picked "Checkbox".


## Read first
- `AGENTS.md`; the ticket (`docket show docket-qy5` in the main checkout `~/dev/utils/docket`).
- The approved pictures: `~/dev/utils/docket-assets/docket-qy5/compact/control-658.png` and `wide/control-1198.png` (lower panel; the upper panel is today), and the mockup report `builds/docket-qy5/report.md` in the main checkout: it gives every place that draws the mark, and notes that steps with several actions (`steps/rich.rs`) have no mark today and put their buttons on the left in a different order.


## Tickets
docket-qy5. Start with `docket update <id> --status in_progress` for each unclaimed ticket in ~/dev/utils/docket.
The coordinator creates new tickets in the main checkout and closes them after verification. Report discovered work rather than creating tickets here.

## Skills
- `tdd` with the headless window tests: an open plain step and an open step with several actions both show the checkbox (larger than today's square, rest, hover and keyboard-focus states as pictured); clicking it, or pressing Space or Enter while it has focus, does what Done does (same event, same record, same receipt or undo if Done has one today); it has an accessible name with the step's text; finished steps keep their tick and are not clickable; "Cannot do" in the finished list is drawn in the red the picture shows; the other machine's step cards (`machines/view/step_cards.rs`) are read-only: say what they show and keep them consistent without making them clickable.
- If step completion has a state table, add the checkbox as another source of the existing Done event; no second path.
- `verify-before-claiming` and `code-review` (Standards, Spec, Risk) before the report.
- Evidence: for `compact` (658) and `wide` (1198), `before.png` (this worktree's base, same fixture) and `after.png`, offscreen with made-up steps like the mockup's, under `builds/docket-qy5/evidence/<change>/` in the main checkout; every file unique, none identical to a mockup, each at most 9,000,000 pixels. List every difference from the picked mockups in the report.

- `verify-before-claiming` before writing the report.
- `code-review` on your diff against 508aa15d931425d90383f99c0d89056d6c23cc56: Standards then Spec (the tickets above), plus Risk for persistence, wire formats, public APIs, shared config or concurrency. Run axes in this session, without subagents. Fix Critical and Important findings, then re-run the gate.

## Decisions already made
- Owner picked "Checkbox" (docket-q-4a1f98a30ee34662). Add result, Cannot do and Done stay.
- Per-action state inside a step with several actions does not exist and is not added: one checkbox per step.
- Do not change the order or side of the buttons on either kind of step card: the owner has been asked about that separately and has not answered.


## Scope and boundaries
- Allowed: `crates/docket-window/src/steps.rs`, `steps/`, the theme widget if a checkbox widget belongs there, tests and capture fixtures, the spec line for Your steps.
- Protected, do not change: lint tables, `guard/`, `scripts/`, `.github/`, `clippy.toml`, `deny.toml`, `rustfmt.toml`, `crates/docket-platform/tests/boundary.rs`, Cargo files.
- This is the owner's working desktop and other builds are running. Heavy commands one at a time, `nice -n 19`, `CARGO_BUILD_JOBS=3`, `RUST_TEST_THREADS=4`. If picture-loading tests fail only during the full gate, rerun them alone before concluding anything. No ticket label on scratch terminals. Never drive, capture or close the owner's own window. Never write a step, result or done mark to the real store.
- Do not create, copy or edit ticket files. No push, no pull request, no ticket close. Questions to me with `hc send`.
- Before the final captures: merge `origin/feat/docket-dnc.37.3-split-desk` and commit.


## Browser checks
None.

For a registered app, use `devserve`. It finds the app folder from anywhere in the worktree. If it lists several apps, choose the one under test. For user-facing work, start from this worktree with `DEVSERVE_OWNER=try-it-docket-qy5 devserve up`; otherwise use the launch owner docket-stepbox. Confirm `devserve ls --json` shows this worktree and owner; report unit, URL, database and browser evidence. Report startup or ownership failure rather than improvising a server. For user-facing work, use `walkthrough` to write `builds/docket-qy5/walkthrough.json`, seed this preview and run `walkthrough record` against it. Leave the preview running for coordinator close-out; screenshots remain required.
For an unregistered app, use separate ports and a database unique to this worktree. Registration needs operator approval.

## Build loop
Send material blockers to the coordinator with `hc send`. Work until every done criterion holds. Hand off early only near the context limit (above about 85%), at a clean, green point, with a precise list of what remains; a table without its executor is not a stopping point. A partial report must say partial.

## Design
docket-qy5 docket-q-4a1f98a30ee34662 7db169982287cde4ca9ad66c0aacd8bcfafab7dae8599e0bf5c552148409f020 Checkbox


## Done when
- `scripts/gate.sh` exits 0, the worktree is clean, and the report (Try it, Evidence with the two pairs, differences from the mockups, review, Not verified, commits) is sent as `[docket-qy5 report] PATH`.

## Report back
At the standing-rules report path: what changed, evidence, review findings per axis (fixed and open), remaining work, commit SHA(s) if any, and final gate output. Include a `## Try it` block for user-facing work: preview unit, owner and URL; walkthrough JSON path; seed commands with preview database settings; recording command, result and video path. Then send the report path as specified above.
