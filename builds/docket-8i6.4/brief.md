# Brief: docket-8i6.4

## Standing rules
- You are a build session. Your coordinator is the Claude Code session in Herdr terminal t1fx. Read `hc --skill` before driving terminals.
- Work only in ~/dev/utils/docket-initline-round on design/docket-8i6.4-line. One writer per worktree. Start no child agents unless this brief explicitly authorizes them. Authorized without asking: the fresh test sessions this brief requires, as read-only interactive pi (`hc run --bg`, `--tools read --no-mcp --no-skills --no-context-files --no-session`) labelled `scratch=1` and `ticket=docket-8i6.4`, at most five at a time. No other child sessions.
- Run one heavy command at a time (full suites, compiles, bundlers) under `nice -n 19`. Cap parallel jobs at about a quarter of the machine’s cores using the stack’s settings (e.g. `CARGO_BUILD_JOBS`, `RUST_TEST_THREADS`, `mix test --max-cases`, `-j`). Run focused tests while working, then only the gates named under Done when for paths you touched. Builds never run the Python 3.9 check. Publish runs every gate.
- Never push, open a PR or merge. Commit policy: granular commits authorized here. The coordinator owns publication.
- Use only the ticket repo's offline ticket and document commands: `docket`, run in the main checkout ~/dev/utils/docket (see the `tickets` skill's Ticket tool rule). Never run a tracker's service verbs or start its units. Never run `docket question`, `docket hold`, `docket release` or `docket go` on the real repo from a build. Use a scratch repo for probes.
- Never run `hc` with `XDG_RUNTIME_DIR` changed.
- Start every terminal with `hc run --label ticket=docket-8i6.4 --label scratch=1` so retire can find it in any space.
- Never stop or restart herdr-core or quit Herdr. Never interrupt or kill a terminal you did not start. Terminal removal belongs to the coordinator: stop your own test sessions with `hc kill`, one plain command per line, and list their addresses in the report. Send only to your coordinator or your own authorized children.
- If a guard refuses a command, read the refusal. If it states the accepted form, use that form; otherwise do not route around it in any form, and report the exact command and refusal. Run `git commit` as its own command with `git -C <literal path>`, never chained after `cd` or other commands.
- A question for Ryan goes to the coordinator: `hc send t1fx "[docket-8i6.4 question] <question, options and recommendation>"`. Then wait for the answer in your own terminal; do not guess on anything that changes what gets built. Silence is not an answer.
- For `Design round: mockups only`, produce only `design-pack` views under ~/dev/utils/docket/builds/docket-8i6.4/ and throwaway prototype commits on this branch. Leave separate PNGs for every option in this worktree’s `.pi/design/TICKET/NAME/FILE.png`. Run `hc send t1fx "[docket-8i6.4 images] <folder and proposed option/change names>"` for the coordinator to publish images only. Wait for the `pr-assets` commit. Report the folder, option → change mapping and each pinned URL on its own `Image: https://github.com/OWNER/REPO/blob/FULL_COMMIT/TICKET/NAME/FILE.png?raw=true` line in evidence order. No product build or Try it.
- If work would change what a user sees beyond the Design section, stop. Send the coordinator a question describing what would change. The coordinator marks the ticket and re-asks. Do not build it or change labels to bypass review.
- Write your report to ~/dev/utils/docket/builds/docket-8i6.4/report.md, not inside this worktree. Then run `hc send t1fx "[docket-8i6.4 report] ~/dev/utils/docket/builds/docket-8i6.4/report.md"`.
- If a report or question send is refused or fails, stay in this turn. Retry the same plain `hc send` every 3 minutes until delivered or 20 retries (one hour). Check `hc read` first if delivery is uncertain. Never use `--force`: it can answer the coordinator's dialog.
- After an hour of failed retries, stop and report the blocker locally with the retained report path or question.
- If the coordinator re-announces its address, use that address for subsequent questions and reports.

## Goal
Design round, mockups only, for docket-8i6.4: the window's coordinator line follows the selected initiative (top-level epic), and the window shows which coordinator covers each initiative. Spec decisions 5, 6 and 15 and the initiative coordinator lifecycle (`docs/specs/epic-coordinators.md`, now on the integration branch). Nothing from this branch merges.


## Read first
- `AGENTS.md`; `docket show docket-8i6.4` and `docket show docket-8i6` in the main checkout `~/dev/utils/docket`.
- The design round rules in the `dispatch` skill (`launch.md`, Design round; `closeout.md`, step 3) and the `design-pack`, `ui-patterns`, `ux-laws` and `ux-critique` skills.
- The spec and its pack `docs/specs/epic-coordinators.design.md` (UI section: states and copy for the line).
- Today's coordinator line (Focus, Start, Resume, Ended; paired chat from pull request 278), the project picker and board, Work approvals, and the scoped lookup from pull requests 276 and 281 (`Config::initiatives`, `Config::link_for`).


## Tickets
docket-8i6.4. The coordinator has claimed the tickets. Do not change ticket status.
The coordinator creates new tickets in the main checkout and closes them after verification. Report discovered work rather than creating tickets here.

## Skills
- Show today and the proposal at 658 and 1198 with realistic made-up data: one repo with a repo coordinator, two initiatives each with its own coordinator (one live, one ended), a third initiative with none (covered by the repo coordinator), and one initiative in conflict (two coordinators for one scope).
- Options, clearly different: `follows` (the single coordinator line changes with the selected initiative, with the initiative's name on it, falling back to the repo coordinator with "Covered by the repo coordinator"); `stacked` (the repo coordinator line stays, and a second line for the selected initiative's coordinator appears under it); a third only if you find a real reason, otherwise omit it and say why.
- In every option show where Start on an epic lives, and how Work approvals and the board show which coordinator covers each initiative.
- Change folders: `line-658`, `line-1198` (the coordinator line for the selected initiative, in each lifecycle state: live, ended with Resume, none with Start, conflict); `coverage-658`, `coverage-1198` (Work approvals or the board showing coverage per initiative); one file per option plus `today-<width>.png`.
- Take every capture through the normal capture path (`Request::Shot`, the `capture_motion` guard). Honest offscreen renders of the real window from a throwaway prototype, not HTML. Each picture shows ONE option in ONE whole window; no stacked comparisons, no captions drawn in. Nothing may overlap, clip or run outside its container: inspect every picture at full size and state the measured check in the report.
- Made-up data with realistic text: long ticket titles (up to 160 characters), the longest ticket number in use (`docket-dnc.37.17`), 90-character epic names, thirty or more tickets across six epics where tickets are listed.
- The owner's standing taste: colour must carry information; he dislikes the typical minimalist look; match Herdr's look; every colour from the theme; bundled Lucide icons only.
- Run `ux-critique` on your own captures before sending and fix what it finds.
- One PNG per picture under this worktree's `.pi/design/docket-8i6.4/<change>/<file>.png`; each file unique; at most 16 in total.
- Send `[docket-8i6.4 images]` with the option names, change names and file list, and wait for the pinned commit from me before writing the report.

- `verify-before-claiming` before writing the report.
- `code-review` on your diff against ce55984ce362691a0f1a5d536718399997d6301d: Standards then Spec (the tickets above), plus Risk for persistence, wire formats, public APIs, shared config or concurrency. Run axes in this session, without subagents. Fix Critical and Important findings, then re-run the gate.

## Decisions already made
- Mockups only; no change to routing, labels or records.
- Never start a real coordinator, scoped or not; made-up machines and scratch stores only. No chat session per initiative (decision 5).


## Scope and boundaries
- Allowed: prototype edits under `crates/docket-window/src/` and capture fixtures, and `.pi/design/`. Throwaway: nothing here is published.
- Protected, do not change: lint tables, `guard/`, `scripts/`, `.github/`, `clippy.toml`, `deny.toml`, `rustfmt.toml`, `crates/docket-platform/tests/boundary.rs`, Cargo files.
- Several other builds are running. Heavy commands one at a time, `nice -n 19` and `CARGO_BUILD_JOBS=2`, `RUST_TEST_THREADS=2`. Never drive, capture or close the owner's own window.
- Do not create, copy or edit ticket files. No push, no pull request, no ticket close. Questions to me with `hc send t1fx`.


## Browser checks
None.

For a registered app, use `devserve`. It finds the app folder from anywhere in the worktree. If it lists several apps, choose the one under test. For user-facing work, start from this worktree with `DEVSERVE_OWNER=try-it-docket-8i6.4 devserve up`; otherwise use the launch owner docket-initline-round. Confirm `devserve ls --json` shows this worktree and owner; report unit, URL, database and browser evidence. Report startup or ownership failure rather than improvising a server. For user-facing work, use `walkthrough` to write `builds/docket-8i6.4/walkthrough.json`, seed this preview and run `walkthrough record` against it. Leave the preview running for coordinator close-out; screenshots remain required.
For an unregistered app, use separate ports and a database unique to this worktree. Registration needs operator approval.

## Build loop
Send material blockers to the coordinator with `hc send`. Work until every done criterion holds. Hand off early only near the context limit (above about 85%), at a clean, green point, with a precise list of what remains; a table without its executor is not a stopping point. A partial report must say partial.

## Design
Design round: mockups only


## Done when
- The images are sent, I have returned the pinned commit, and the report lists each option, the overlap check, each change and one `Image: URL` line per picture.

## Report back
Write one file at the standing-rules report path:
- Coordinator marked this brief `Small` under Done when: use the `pr` skill’s format only (Summary, Evidence, Merge Danger), then append `## Review notes` with findings per axis and anything unverified. The coordinator creates `pr.md`.
- Otherwise: what changed, evidence, review findings per axis (fixed and open), remaining work, commit SHA(s) if any, and final gate output.

For either format, include a `## Try it` block for user-facing work: preview unit, owner and URL; walkthrough JSON path; seed commands with preview database settings; recording command, result and video path. Then send the report path as specified above.
