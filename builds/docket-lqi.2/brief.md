# Brief: docket-lqi.2

## Standing rules
- You are a build session. Your coordinator is the Claude Code session in Herdr terminal t1fx. Read `hc --skill` before driving terminals.
- Work only in /home/rpmessner/dev/utils/docket-macfirst on feat/docket-lqi.2-mac-first-window. One writer per worktree. Start no child agents unless this brief explicitly authorizes them.
- Never push, open a PR or merge. Commit policy: granular commits authorized here. The coordinator owns publication.
- Use only the ticket repo's offline ticket and document commands: `docket`, run in the main checkout /home/rpmessner/dev/utils/docket (see the `tickets` skill's Ticket tool rule). Never run a tracker's service verbs or start its units. Never run `docket question`, `docket hold`, `docket release` or `docket go` on the real repo from a build. Use a scratch repo for probes.
- Never run `hc` with `XDG_RUNTIME_DIR` changed.
- Start every terminal with `hc run --label ticket=docket-lqi.2 --label scratch=1` so retire can find it in any space.
- Never stop or restart herdr-core or quit Herdr. Never interrupt or kill a terminal you did not start. Terminal removal belongs to the coordinator: stop your own test sessions with `hc kill`, one plain command per line, and list their addresses in the report. Send only to your coordinator or your own authorized children.
- If a guard refuses a command, read the refusal. If it states the accepted form, use that form; otherwise do not route around it in any form, and report the exact command and refusal. Run `git commit` as its own command with `git -C <literal path>`, never chained after `cd` or other commands.
- A question for Ryan goes to the coordinator: `hc send t1fx "[docket-lqi.2 question] <question, options and recommendation>"`. Then wait for the answer in your own terminal; do not guess on anything that changes what gets built. Silence is not an answer.
- Write your report to /home/rpmessner/dev/utils/docket/builds/docket-lqi.2/report.md, not inside this worktree. Then run `hc send t1fx "[docket-lqi.2 report] /home/rpmessner/dev/utils/docket/builds/docket-lqi.2/report.md"`.
- If a report or question send is refused or fails, stay in this turn. Retry the same plain `hc send` every 3 minutes until delivered or 20 retries (one hour). Check `hc read` first if delivery is uncertain. Never use `--force`: it can answer the coordinator's dialog.
- After an hour of failed retries, stop and report the blocker locally with the retained report path or question.
- If the coordinator re-announces its address, use that address for subsequent questions and reports.

## Goal
The first macOS slice: the docket window builds on a Mac and opens on real tickets there. The owner approved the epic and answered the spec's five questions; `docs/specs/macos.md` (M1, M2) is the requirement. At the end the owner runs one terminal command on `work_mac`, sees his tickets in the List and one ticket's detail, compares with the CLI, and closes the window.


## Read first
- `AGENTS.md`; `tickets/docket-lqi.2.md` and `tickets/docket-lqi.md` in this worktree; `docs/specs/macos.md` in full (M1, M2 are yours; the rest tells you what not to build yet); `builds/docket-lqi.1/report.md` Round 2.
- `docs/platform.md`, `crates/docket-platform/` in full, `crates/docket-platform/tests/boundary.rs` (read only), every `cfg(target_os` and Linux-only dependency in `Cargo.toml` files (Wayland, notify-rust, inotify and the like), `crates/docket-window/src/lib.rs` start-up path.
- GPUI at the version pinned in `Cargo.lock`: read the pinned source in the cargo registry for its macOS platform requirements; do not rely on memory.


## Tickets
docket-lqi.2. Start with `docket update <id> --status in_progress` for each unclaimed ticket in /home/rpmessner/dev/utils/docket.
The coordinator creates new tickets in the main checkout and closes them after verification. Report discovered work rather than creating tickets here.

## Skills
- The seam is the compiler on macOS, which this machine does not have. Use the feedback loop below; `tdd` where a behaviour (a refused protected read, an absent watcher) can be tested on Linux through the platform boundary.

- `verify-before-claiming` before writing the report.
- `code-review` on your diff against 4c1596021dc9c2a1df96587c205a2f2e277c0830: Standards then Spec (the tickets above), plus Risk for persistence, wire formats, public APIs, shared config or concurrency. Run axes in this session, without subagents. Fix Critical and Important findings, then re-run the gate.

## Decisions already made
- One window crate. OS calls, target selection and native event translation stay in `docket-platform` behind the existing boundary; the boundary test, lint floor and unsafe-code ban are not weakened to add a backend.
- What is not built yet fails closed and says so: file watching (slice E), protected reads (slice F), notifications (slice P), primary selection (omitted on macOS). The window must open, list and show a ticket without them and without Herdr. Paths follow the owner's answer: the same XDG folders as on Linux (slice B finishes the runtime folder; do the minimum to start).
- Feedback loop, since nothing here can compile for macOS: add a hosted check, `.github/workflows/macos.yml`, a single job on a macOS runner that runs `cargo build --locked` for the CLI with default features and with `--no-default-features`, and compiles the workspace tests without running display tests. This pulls the compile half of slice S forward; slice S later adds the test suites and makes it required. Pin action versions by commit; no secrets; read-only token permissions; triggered on pull requests and on pushes to branches named `feat/docket-lqi.*`. You do not push. When you want a run, commit and send me `[docket-lqi.2 push]`; I push the branch and send you the run's result and failing log lines. Batch your changes: each round trip costs minutes. First try `cargo check --target aarch64-apple-darwin` locally (you may run `rustup target add aarch64-apple-darwin`); if build scripts need the Apple SDK, say so once and use the hosted loop only.
- The owner rule (docket-q-bf2aaa3c4a54e7fe): builds never open or capture a window on the Mac, and you do not contact `work_mac` at all. The interactive check is the owner's: your report gives him the exact commands for a checkout on that machine and what he should see.
- Linux behaviour does not change: the Linux gate passes untouched and the default features stay as they are on Linux.


## Scope and boundaries
- Allowed: `crates/docket-platform/` (not its boundary test), `crates/docket-window/`, `crates/docket-cli/`, crate `Cargo.toml` files and `Cargo.lock` only as far as target-specific dependencies require (this is the one slice where Cargo files may change: list every dependency change in the report with the reason), `.github/workflows/macos.yml`, `docs/specs/macos.md` for corrections found while building, `docs/platform.md`, `README.md`.
- Protected, do not change: lint tables, `guard/`, `scripts/`, `clippy.toml`, `deny.toml`, `rustfmt.toml`, `crates/docket-platform/tests/boundary.rs`. If `deny.toml` must change for a macOS-only dependency, stop and send me the exact line: the owner approves that edit. Functions stay under the lint's 100 lines.
- This repo is public: the other machine is only ever `work_mac`; nothing about it goes in any file.
- This is the owner's working desktop and several builds are running. Heavy commands one at a time, `nice -n 19` and `CARGO_BUILD_JOBS=4`; focused tests while working, the full gate once at the end. No ticket label on scratch terminals. Never drive, capture or close the owner's own window.
- Do not create, copy or edit ticket files other than through `docket` on your own ticket. Merge `origin/feat/docket-dnc.37.3-split-desk` before your final gate.


## Browser checks
None.

For a registered app, use `devserve`. It finds the app folder from anywhere in the worktree. If it lists several apps, choose the one under test. For user-facing work, start from this worktree with `DEVSERVE_OWNER=try-it-docket-lqi.2 devserve up`; otherwise use the launch owner docket-macfirst. Confirm `devserve ls --json` shows this worktree and owner; report unit, URL, database and browser evidence. Report startup or ownership failure rather than improvising a server. For user-facing work, use `walkthrough` to write `builds/docket-lqi.2/walkthrough.json`, seed this preview and run `walkthrough record` against it. Leave the preview running for coordinator close-out; screenshots remain required.
For an unregistered app, use separate ports and a database unique to this worktree. Registration needs operator approval.

## Build loop
Send material blockers to the coordinator with `hc send`. Work until every done criterion holds. Hand off early only near the context limit (above about 85%), at a clean, green point, with a precise list of what remains; a table without its executor is not a stopping point. A partial report must say partial.

## Done when
- The hosted macOS job is green for both variants on your last pushed commit (I confirm the run).
- The Linux gate passes: `nice -n 19 env CARGO_BUILD_JOBS=4 RUST_TEST_THREADS=4 scripts/gate.sh` exits 0.
- Every unavailable service fails closed with a stated message; tested where the boundary allows.
- Dependency changes listed. `docs/platform.md` updated.
- A `## Try it` block for the owner's trial on `work_mac`: the commands, what he should see in the List and in a ticket, and what is expected not to work yet.

## Report back
At the standing-rules report path: what changed, evidence, review findings per axis (fixed and open), remaining work, commit SHA(s) if any, and final gate output. Include a `## Try it` block for user-facing work: preview unit, owner and URL; walkthrough JSON path; seed commands with preview database settings; recording command, result and video path. Then send the report path as specified above.
