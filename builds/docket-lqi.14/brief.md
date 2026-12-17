# Brief: docket-lqi.14

## Standing rules
- You are a build session. Your coordinator is the Claude Code session in Herdr terminal t1fx. Read `hc --skill` before driving terminals.
- Work only in ~/dev/utils/docket-macswipe on feat/docket-lqi.14-swipe-history. One writer per worktree. Start no child agents unless this brief explicitly authorizes them. Authorized without asking: the fresh test sessions this brief requires, as read-only interactive pi (`hc run --bg`, `--tools read --no-mcp --no-skills --no-context-files --no-session`) labelled `scratch=1` and `ticket=docket-lqi.14`, at most five at a time. No other child sessions.
- Run one heavy command at a time (full suites, compiles, bundlers) under `nice -n 19`. Cap parallel jobs at about a quarter of the machine’s cores using the stack’s settings (e.g. `CARGO_BUILD_JOBS`, `RUST_TEST_THREADS`, `mix test --max-cases`, `-j`). Run focused tests while working, then the full gate once at the end.
- Never push, open a PR or merge. Commit policy: granular commits authorized here. The coordinator owns publication.
- Use only the ticket repo's offline ticket and document commands: `docket`, run in the main checkout ~/dev/utils/docket (see the `tickets` skill's Ticket tool rule). Never run a tracker's service verbs or start its units. Never run `docket question`, `docket hold`, `docket release` or `docket go` on the real repo from a build. Use a scratch repo for probes.
- Never run `hc` with `XDG_RUNTIME_DIR` changed.
- Start every terminal with `hc run --label ticket=docket-lqi.14 --label scratch=1` so retire can find it in any space.
- Never stop or restart herdr-core or quit Herdr. Never interrupt or kill a terminal you did not start. Terminal removal belongs to the coordinator: stop your own test sessions with `hc kill`, one plain command per line, and list their addresses in the report. Send only to your coordinator or your own authorized children.
- If a guard refuses a command, read the refusal. If it states the accepted form, use that form; otherwise do not route around it in any form, and report the exact command and refusal. Run `git commit` as its own command with `git -C <literal path>`, never chained after `cd` or other commands.
- A question for Ryan goes to the coordinator: `hc send t1fx "[docket-lqi.14 question] <question, options and recommendation>"`. Then wait for the answer in your own terminal; do not guess on anything that changes what gets built. Silence is not an answer.
- For `Design round: mockups only`, produce only `design-pack` views under ~/dev/utils/docket/builds/docket-lqi.14/ and throwaway prototype commits on this branch. Leave separate PNGs for every option in this worktree’s `.pi/design/TICKET/NAME/FILE.png`. Run `hc send t1fx "[docket-lqi.14 images] <folder and proposed option/change names>"` for the coordinator to publish images only. Wait for the `pr-assets` commit. Report the folder, option → change mapping and each pinned URL on its own `Image: https://github.com/OWNER/REPO/blob/FULL_COMMIT/TICKET/NAME/FILE.png?raw=true` line in evidence order. No product build or Try it.
- If work would change what a user sees beyond the Design section, stop. Send the coordinator a question describing what would change. The coordinator marks the ticket and re-asks. Do not build it or change labels to bypass review.
- Write your report to ~/dev/utils/docket/builds/docket-lqi.14/report.md, not inside this worktree. Then run `hc send t1fx "[docket-lqi.14 report] ~/dev/utils/docket/builds/docket-lqi.14/report.md"`.
- If a report or question send is refused or fails, stay in this turn. Retry the same plain `hc send` every 3 minutes until delivered or 20 retries (one hour). Check `hc read` first if delivery is uncertain. Never use `--force`: it can answer the coordinator's dialog.
- After an hour of failed retries, stop and report the blocker locally with the retained report path or question.
- If the coordinator re-announces its address, use that address for subsequent questions and reports.

## Goal
Build docket-lqi.14, macOS slice M: two-finger swipe goes Back and Forward through the window's history on the Mac. Requirement: `docs/specs/macos.md` M11: trace system gesture delivery first; check one travel per swipe, cancellation, the system setting turned off, no conflict with panning the Graph, and no action replay.


## Read first
- `AGENTS.md`; the ticket (`docket show docket-lqi.14` in the main checkout `~/dev/utils/docket`); `docs/specs/macos.md` in full (M11 is yours); `builds/docket-lqi.1/report.md` Round 2; `builds/docket-lqi.13/report-r2.md` (the merged Graph pan and pinch slice, which shares gesture input); `builds/docket-lqi.12/report-r2.md` (Command shortcuts, including history keys).
- The window's history (Back/Forward) and its input translation in `crates/docket-window/` and `crates/docket-platform/src/`; `docs/platform.md`.


## Tickets
docket-lqi.14. Start with `docket update <id> --status in_progress` for each unclaimed ticket in ~/dev/utils/docket.
The coordinator creates new tickets in the main checkout and closes them after verification. Report discovered work rather than creating tickets here.

## Skills
- `tdd` through the platform boundary on Linux: express the gesture as the platform event the Mac will deliver and test the history's response there: one completed swipe moves exactly one step; a cancelled swipe moves none; with the setting off nothing moves; a swipe that starts over the Graph pans the Graph and does not navigate; replaying the same event does not repeat a record-changing action.
- M11 says trace actual events first. You cannot run a Mac: write the cheapest tracing the owner can run once (an environment variable that logs gesture events to the window log) and base the translation on Apple's documented behaviour and GPUI's source for the pinned version (read the vendored source, do not rely on memory). Say plainly what is assumed until the owner's trace confirms it.
- macOS-only tests are `cfg(target_os = "macos")` and run on the hosted job. You do not push: commit and send `[docket-lqi.14 push request] <what to check>`; at most two runs.
- `verify-before-claiming` and `code-review` (Standards, Spec, Risk) before the report.

- `verify-before-claiming` before writing the report.
- `code-review` on your diff against e8a700d4fa678c1c11b7b86f750b441e4fdb7342: Standards then Spec (the tickets above), plus Risk for persistence, wire formats, public APIs, shared config or concurrency. Run axes in this session, without subagents. Fix Critical and Important findings, then re-run the gate.

## Decisions already made
- Owner rule (docket-q-bf2aaa3c4a54e7fe): builds never open or capture a window on the Mac and never contact `work_mac`. Your report ends with one exact owner step: what to run, which swipes to make, what he should see, and how to send back the trace.
- One window crate; OS calls stay in `docket-platform`. Linux behaviour does not change.
- Hosted Mac window tests pin the bundled font and use 0700 temporary runtime folders.


## Scope and boundaries
- Allowed: `crates/docket-platform/` (not its boundary test), `crates/docket-window/`, `docs/specs/macos.md` for corrections, `docs/platform.md`.
- This repo is public: the other machine is only ever `work_mac`.
- Protected, do not change: lint tables, `guard/`, `scripts/`, `.github/`, `clippy.toml`, `deny.toml`, `rustfmt.toml`, `crates/docket-platform/tests/boundary.rs`, Cargo files. If a Cargo line must change, stop and send me the exact line.
- This is the owner's working desktop and several other builds are running. Heavy commands one at a time, `nice -n 19`, `CARGO_BUILD_JOBS=2`, `RUST_TEST_THREADS=2`. No ticket label on scratch terminals. Never drive, capture or close the owner's own window.
- Do not create, copy or edit ticket files. No push, no pull request, no ticket close. Questions to me with `hc send`.


## Browser checks
None.

For a registered app, use `devserve`. It finds the app folder from anywhere in the worktree. If it lists several apps, choose the one under test. For user-facing work, start from this worktree with `DEVSERVE_OWNER=try-it-docket-lqi.14 devserve up`; otherwise use the launch owner docket-macswipe. Confirm `devserve ls --json` shows this worktree and owner; report unit, URL, database and browser evidence. Report startup or ownership failure rather than improvising a server. For user-facing work, use `walkthrough` to write `builds/docket-lqi.14/walkthrough.json`, seed this preview and run `walkthrough record` against it. Leave the preview running for coordinator close-out; screenshots remain required.
For an unregistered app, use separate ports and a database unique to this worktree. Registration needs operator approval.

## Build loop
Send material blockers to the coordinator with `hc send`. Work until every done criterion holds. Hand off early only near the context limit (above about 85%), at a clean, green point, with a precise list of what remains; a table without its executor is not a stopping point. A partial report must say partial.

## Design
None: nothing a user sees changes.


## Done when
- M11's behaviour is tested, macOS tests green on a hosted run (result in the report), what needs a screen is listed, and a `## Try it` block gives the one exact owner step.
- `scripts/gate.sh` exits 0, the worktree is clean and committed, and the report is sent as `[docket-lqi.14 report] PATH`.

## Report back
At the standing-rules report path: what changed, evidence, review findings per axis (fixed and open), remaining work, commit SHA(s) if any, and final gate output. Include a `## Try it` block for user-facing work: preview unit, owner and URL; walkthrough JSON path; seed commands with preview database settings; recording command, result and video path. Then send the report path as specified above.
