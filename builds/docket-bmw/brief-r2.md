# Brief: docket-bmw

## Standing rules
- You are a build session. Your coordinator is the Claude Code session in Herdr terminal t1fx. Read `hc --skill` before driving terminals.
- Work only in ~/dev/utils/docket-prcard on feat/docket-bmw-pr-checklist-summary. One writer per worktree. Start no child agents unless this brief explicitly authorizes them. Authorized without asking: the fresh test sessions this brief requires, as read-only interactive pi (`hc run --bg`, `--tools read --no-mcp --no-skills --no-context-files --no-session`) labelled `scratch=1` and `ticket=docket-bmw`, at most five at a time. No other child sessions.
- Run one heavy command at a time (full suites, compiles, bundlers) under `nice -n 19`. Cap parallel jobs at about a quarter of the machine’s cores using the stack’s settings (e.g. `CARGO_BUILD_JOBS`, `RUST_TEST_THREADS`, `mix test --max-cases`, `-j`). Run focused tests while working, then the full gate once at the end.
- Never push, open a PR or merge. Commit policy: granular commits authorized here. The coordinator owns publication.
- Use only the ticket repo's offline ticket and document commands: `docket`, run in the main checkout ~/dev/utils/docket (see the `tickets` skill's Ticket tool rule). Never run a tracker's service verbs or start its units. Never run `docket question`, `docket hold`, `docket release` or `docket go` on the real repo from a build. Use a scratch repo for probes.
- Never run `hc` with `XDG_RUNTIME_DIR` changed.
- Start every terminal with `hc run --label ticket=docket-bmw --label scratch=1` so retire can find it in any space.
- Never stop or restart herdr-core or quit Herdr. Never interrupt or kill a terminal you did not start. Terminal removal belongs to the coordinator: stop your own test sessions with `hc kill`, one plain command per line, and list their addresses in the report. Send only to your coordinator or your own authorized children.
- If a guard refuses a command, read the refusal. If it states the accepted form, use that form; otherwise do not route around it in any form, and report the exact command and refusal. Run `git commit` as its own command with `git -C <literal path>`, never chained after `cd` or other commands.
- A question for Ryan goes to the coordinator: `hc send t1fx "[docket-bmw question] <question, options and recommendation>"`. Then wait for the answer in your own terminal; do not guess on anything that changes what gets built. Silence is not an answer.
- For `Design round: mockups only`, produce only `design-pack` views under ~/dev/utils/docket/builds/docket-bmw/ and throwaway prototype commits on this branch. Leave separate PNGs for every option in this worktree’s `.pi/design/TICKET/NAME/FILE.png`. Run `hc send t1fx "[docket-bmw images] <folder and proposed option/change names>"` for the coordinator to publish images only. Wait for the `pr-assets` commit. Report the folder, option → change mapping and each pinned URL on its own `Image: https://github.com/OWNER/REPO/blob/FULL_COMMIT/TICKET/NAME/FILE.png?raw=true` line in evidence order. No product build or Try it.
- If work would change what a user sees beyond the Design section, stop. Send the coordinator a question describing what would change. The coordinator marks the ticket and re-asks. Do not build it or change labels to bypass review.
- Write your report to ~/dev/utils/docket/builds/docket-bmw/report-r2.md, not inside this worktree. Then run `hc send t1fx "[docket-bmw report] ~/dev/utils/docket/builds/docket-bmw/report-r2.md"`.
- If a report or question send is refused or fails, stay in this turn. Retry the same plain `hc send` every 3 minutes until delivered or 20 retries (one hour). Check `hc read` first if delivery is uncertain. Never use `--force`: it can answer the coordinator's dialog.
- After an hour of failed retries, stop and report the blocker locally with the retained report path or question.
- If the coordinator re-announces its address, use that address for subsequent questions and reports.

## Goal
Build docket-bmw: a pull request card's design checklist is short when everything passed and laid out as one consistent grid when it is shown. The owner picked "Summary": all passed → one line ("Design evidence ready · 6 changes · 12 pictures") with a "Show changes" disclosure, closed by default; a problem → the problems first as today, and the changes as a grid with fixed tick columns.


## Read first
- `AGENTS.md`; the ticket (`docket show docket-bmw` in the main checkout `~/dev/utils/docket`).
- The approved pictures in `~/dev/utils/docket-assets/docket-bmw/`: `passed-658/summary.png`, `passed-1198/summary.png`, `problem-658/summary.png`, `problem-1198/summary.png`; and `problem-658/table.png` for the grid the open list uses.
- The mockup report `builds/docket-bmw/report.md` in the main checkout (card heights per option, the overlap check, what the prototype changed in `crates/docket-window/src/pulls/checklist.rs`).


## Tickets
docket-bmw. Start with `docket update <id> --status in_progress` for each unclaimed ticket in ~/dev/utils/docket.
The coordinator creates new tickets in the main checkout and closes them after verification. Report discovered work rather than creating tickets here.

## Skills
- `tdd` with the headless window tests, first failing on the base, at 658 and 1198, with six changes whose descriptions run from 3 to 30 words:
  - all passed: one summary line with the right counts and a closed "Show changes"; opening it shows the grid; the open/closed choice is per pull request and survives a refresh of the list; click, Enter and Space toggle it; it has an accessible name and state.
  - a problem (missing After, picture too large, download failed with Retry): the gap lines and picture-failure rows first, exactly as today including per-picture Retry; then the grid, open, failing changes first; the summary line says how many of how many need fixes.
  - the grid: headings Visual, Before, After once; every tick's x is identical on every row (the owner's complaint: "sometimes the checklist is inline sometimes its on a new line"); name and description use the card's width; no text crosses its row or enters a tick column; a long description wraps or shortens inside its cell as pictured; passed, missing and must-replace differ by colour and sign.
  - row cards in the compact list (`pulls/view.rs` rows, the other machine's read-only pull cards) show the same summary line; say what they showed before.
- The disclosure is small state: if the pull card already has a state table for its checklist (picture states do), hang it there; no loose flags.
- `verify-before-claiming` and `code-review` (Standards, Spec, Risk) before the report.
- Evidence: for each of the four change names (`passed-658`, `passed-1198`, `problem-658`, `problem-1198`), `before.png` (this worktree's base, same fixture and width) and `after.png`, whole window, offscreen, the made-up pull request from the mockups, under `builds/docket-bmw/evidence/<change>/` in the main checkout; every file unique, none identical to a mockup, each at most 9,000,000 pixels; nothing overlapping or clipped. List every difference from the picked mockups in the report.

- `verify-before-claiming` before writing the report.
- `code-review` on your diff against 36b32670b27d0f91d8d89bbf427ad718741427bb: Standards then Spec (the tickets above), plus Risk for persistence, wire formats, public APIs, shared config or concurrency. Run axes in this session, without subagents. Fix Critical and Important findings, then re-run the gate.

## Decisions already made
- Owner picked "Summary" (docket-q-6966f188c8d74d7f). No grouping of widths into one row.
- What is checked, when Approve and Send back are offered, and Retry are unchanged. A passed check is never hidden without its count and a way to open it.


## Scope and boundaries
- Allowed: `crates/docket-window/src/pulls/` (checklist and the card and row that host it), the other machine's pull card only for the same summary line, tests and capture fixtures, the spec paragraph for the pull request card.
- Protected, do not change: lint tables, `guard/`, `scripts/`, `.github/`, `clippy.toml`, `deny.toml`, `rustfmt.toml`, `crates/docket-platform/tests/boundary.rs`, Cargo files.
- Other builds are changing the List rows and the Decisions tabs under All projects; stay out of `list/`, `view/panes.rs` and `desk.rs`.
- This is the owner's working desktop and other builds are running. Heavy commands one at a time, `nice -n 19`, `CARGO_BUILD_JOBS=3`, `RUST_TEST_THREADS=4`. If picture-loading tests fail only during the full gate, rerun them alone before concluding anything. No ticket label on scratch terminals. Never drive, capture or close the owner's own window. No real GitHub traffic.
- Do not create, copy or edit ticket files. No push, no pull request, no ticket close. Questions to me with `hc send`.
- Before the final captures: merge `origin/feat/docket-dnc.37.3-split-desk` and commit.


## Browser checks
None.

For a registered app, use `devserve`. It finds the app folder from anywhere in the worktree. If it lists several apps, choose the one under test. For user-facing work, start from this worktree with `DEVSERVE_OWNER=try-it-docket-bmw devserve up`; otherwise use the launch owner docket-prcard. Confirm `devserve ls --json` shows this worktree and owner; report unit, URL, database and browser evidence. Report startup or ownership failure rather than improvising a server. For user-facing work, use `walkthrough` to write `builds/docket-bmw/walkthrough.json`, seed this preview and run `walkthrough record` against it. Leave the preview running for coordinator close-out; screenshots remain required.
For an unregistered app, use separate ports and a database unique to this worktree. Registration needs operator approval.

## Build loop
Send material blockers to the coordinator with `hc send`. Work until every done criterion holds. Hand off early only near the context limit (above about 85%), at a clean, green point, with a precise list of what remains; a table without its executor is not a stopping point. A partial report must say partial.

## Design
docket-bmw docket-q-6966f188c8d74d7f 6751eb95d47a431fe16abf83f222693af78877c7263135e628c35717e66f0601 Summary


## Done when
- `scripts/gate.sh` exits 0, the worktree is clean, and the report (Try it, Evidence with the four pairs, differences from the mockups, review, Not verified, commits) is sent as `[docket-bmw report] PATH`.

## Report back
At the standing-rules report path: what changed, evidence, review findings per axis (fixed and open), remaining work, commit SHA(s) if any, and final gate output. Include a `## Try it` block for user-facing work: preview unit, owner and URL; walkthrough JSON path; seed commands with preview database settings; recording command, result and video path. Then send the report path as specified above.
