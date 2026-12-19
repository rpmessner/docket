# Brief: docket-lqi.4

## Standing rules
- You are a build session. Your coordinator is the Claude Code session in Herdr terminal t1fx. Read `hc --skill` before driving terminals.
- Work only in ~/dev/utils/docket-macaddr on feat/docket-lqi.4-address-window. One writer per worktree. Start no child agents unless this brief explicitly authorizes them. Authorized without asking: the fresh test sessions this brief requires, as read-only interactive pi (`hc run --bg`, `--tools read --no-mcp --no-skills --no-context-files --no-session`) labelled `scratch=1` and `ticket=docket-lqi.4`, at most five at a time. No other child sessions.
- Run one heavy command at a time (full suites, compiles, bundlers) under `nice -n 19`. Cap parallel jobs at about a quarter of the machine’s cores using the stack’s settings (e.g. `CARGO_BUILD_JOBS`, `RUST_TEST_THREADS`, `mix test --max-cases`, `-j`). Run focused tests while working, then the full gate once at the end.
- Never push, open a PR or merge. Commit policy: granular commits authorized here. The coordinator owns publication.
- Use only the ticket repo's offline ticket and document commands: `docket`, run in the main checkout ~/dev/utils/docket (see the `tickets` skill's Ticket tool rule). Never run a tracker's service verbs or start its units. Never run `docket question`, `docket hold`, `docket release` or `docket go` on the real repo from a build. Use a scratch repo for probes.
- Never run `hc` with `XDG_RUNTIME_DIR` changed.
- Start every terminal with `hc run --label ticket=docket-lqi.4 --label scratch=1` so retire can find it in any space.
- Never stop or restart herdr-core or quit Herdr. Never interrupt or kill a terminal you did not start. Terminal removal belongs to the coordinator: stop your own test sessions with `hc kill`, one plain command per line, and list their addresses in the report. Send only to your coordinator or your own authorized children.
- If a guard refuses a command, read the refusal. If it states the accepted form, use that form; otherwise do not route around it in any form, and report the exact command and refusal. Run `git commit` as its own command with `git -C <literal path>`, never chained after `cd` or other commands.
- A question for Ryan goes to the coordinator: `hc send t1fx "[docket-lqi.4 question] <question, options and recommendation>"`. Then wait for the answer in your own terminal; do not guess on anything that changes what gets built. Silence is not an answer.
- For `Design round: mockups only`, produce only `design-pack` views under ~/dev/utils/docket/builds/docket-lqi.4/ and throwaway prototype commits on this branch. Leave separate PNGs for every option in this worktree’s `.pi/design/TICKET/NAME/FILE.png`. Run `hc send t1fx "[docket-lqi.4 images] <folder and proposed option/change names>"` for the coordinator to publish images only. Wait for the `pr-assets` commit. Report the folder, option → change mapping and each pinned URL on its own `Image: https://github.com/OWNER/REPO/blob/FULL_COMMIT/TICKET/NAME/FILE.png?raw=true` line in evidence order. No product build or Try it.
- If work would change what a user sees beyond the Design section, stop. Send the coordinator a question describing what would change. The coordinator marks the ticket and re-asks. Do not build it or change labels to bypass review.
- Write your report to ~/dev/utils/docket/builds/docket-lqi.4/report.md, not inside this worktree. Then run `hc send t1fx "[docket-lqi.4 report] ~/dev/utils/docket/builds/docket-lqi.4/report.md"`.
- If a report or question send is refused or fails, stay in this turn. Retry the same plain `hc send` every 3 minutes until delivered or 20 retries (one hour). Check `hc read` first if delivery is uncertain. Never use `--force`: it can answer the coordinator's dialog.
- After an hour of failed retries, stop and report the blocker locally with the retained report path or question.
- If the coordinator re-announces its address, use that address for subsequent questions and reports.

## Goal
Build docket-lqi.4, macOS slice C: the CLI addresses exactly one running window on the Mac (`docket ui state`, `ui send`, `ui events`). Requirement: `docs/specs/macos.md` M4: claim before bind, bounded I/O, stale and ambiguous peers tested.


## Read first
- `AGENTS.md`; the ticket (`docket show docket-lqi.4` in the main checkout `~/dev/utils/docket`); `docs/specs/macos.md` in full (M4 is yours; the rest tells you what not to build); `builds/docket-lqi.1/report.md` Round 2 (the slice table); `builds/docket-lqi.3/report-r2.md` (the merged folders slice: the private runtime folder your socket lives in).
- How the Linux window is addressed today: the control socket, its claim file and the `ui state/send/events` commands in `crates/docket-cli/` and `crates/docket-window/`, and the OS boundary in `crates/docket-platform/src/`; `docs/platform.md`.


## Tickets
docket-lqi.4. Start with `docket update <id> --status in_progress` for each unclaimed ticket in ~/dev/utils/docket.
The coordinator creates new tickets in the main checkout and closes them after verification. Report discovered work rather than creating tickets here.

## Skills
- `tdd` through the platform boundary on Linux wherever the behaviour can be expressed there (the platform crate already drives Mac policy on Linux in tests); macOS-only tests are `cfg(target_os = "macos")` and run on the hosted Mac job (`.github/workflows/macos.yml`, read only).
- Tests required by M4: a second window refuses to start or takes a distinct address as the spec says; a stale claim left by a killed process is detected and replaced; two live peers are reported as ambiguous, never guessed; every read and write on the socket has a size and time bound (a peer that connects and never writes cannot hang the CLI).
- This machine cannot compile for macOS and you do not push. When you want a hosted Mac run, commit and send me `[docket-lqi.4 push request] <what you want checked>`; I push your branch and send back the result. Batch requests: at most two runs.
- `verify-before-claiming` and `code-review` (Standards, Spec, Risk for the socket protocol and concurrency) before the report.

- `verify-before-claiming` before writing the report.
- `code-review` on your diff against e8a700d4fa678c1c11b7b86f750b441e4fdb7342: Standards then Spec (the tickets above), plus Risk for persistence, wire formats, public APIs, shared config or concurrency. Run axes in this session, without subagents. Fix Critical and Important findings, then re-run the gate.

## Decisions already made
- Owner rule (docket-q-bf2aaa3c4a54e7fe): builds never open or capture a window on the Mac and never contact `work_mac`. The interactive check is the owner's: your report ends with one exact step for him (what to run in the docket checkout on that machine, in isolated runtime folders, and what he should see for state, send and events).
- One window crate. OS calls stay in `docket-platform` behind the existing boundary. Linux behaviour does not change and the Linux gate passes untouched.
- Hosted Mac window tests pin the bundled font (`pin_input_font`) and use 0700 temporary runtime folders; follow that in any new test.
- A hosted run is not evidence of what the owner sees on screen; say so.


## Scope and boundaries
- Allowed: `crates/docket-platform/` (not its boundary test), `crates/docket-window/`, `crates/docket-cli/`, `docs/specs/macos.md` for corrections found while building, `docs/platform.md`.
- Protected, do not change: lint tables, `guard/`, `scripts/`, `.github/`, `clippy.toml`, `deny.toml`, `rustfmt.toml`, `crates/docket-platform/tests/boundary.rs`, Cargo files. If a Cargo line must change, stop and send me the exact line.
- This repo is public: the other machine is only ever `work_mac`; nothing about it goes in any file.
- This is the owner's working desktop and seven other builds are running. Heavy commands one at a time, `nice -n 19`, `CARGO_BUILD_JOBS=2`, `RUST_TEST_THREADS=2`. No ticket label on scratch terminals. Never drive, capture or close the owner's own window; use isolated runtime folders for any window you start.
- Do not create, copy or edit ticket files. No push, no pull request, no ticket close. Questions to me with `hc send`.


## Browser checks
None.

For a registered app, use `devserve`. It finds the app folder from anywhere in the worktree. If it lists several apps, choose the one under test. For user-facing work, start from this worktree with `DEVSERVE_OWNER=try-it-docket-lqi.4 devserve up`; otherwise use the launch owner docket-macaddr. Confirm `devserve ls --json` shows this worktree and owner; report unit, URL, database and browser evidence. Report startup or ownership failure rather than improvising a server. For user-facing work, use `walkthrough` to write `builds/docket-lqi.4/walkthrough.json`, seed this preview and run `walkthrough record` against it. Leave the preview running for coordinator close-out; screenshots remain required.
For an unregistered app, use separate ports and a database unique to this worktree. Registration needs operator approval.

## Build loop
Send material blockers to the coordinator with `hc send`. Work until every done criterion holds. Hand off early only near the context limit (above about 85%), at a clean, green point, with a precise list of what remains; a table without its executor is not a stopping point. A partial report must say partial.

## Design
None: nothing a user sees changes.


## Done when
- M4's behaviour is tested, with the macOS tests green on a hosted run you asked me for (give the result in the report).
- What could not be checked without a screen is listed as such, and a `## Try it` block gives the one exact owner step.
- `scripts/gate.sh` exits 0, the worktree is clean and committed, and the report is sent as `[docket-lqi.4 report] PATH`.

## Report back
At the standing-rules report path: what changed, evidence, review findings per axis (fixed and open), remaining work, commit SHA(s) if any, and final gate output. Include a `## Try it` block for user-facing work: preview unit, owner and URL; walkthrough JSON path; seed commands with preview database settings; recording command, result and video path. Then send the report path as specified above.
