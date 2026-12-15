# Brief: docket-lqi.1

## Standing rules
- You are a build session. Your coordinator is the Claude Code session in Herdr terminal t1fx. Read `hc --skill` before driving terminals.
- Work only in /home/rpmessner/dev/utils/docket-macspec on docs/docket-lqi.1-macos-spec. One writer per worktree. Start no child agents unless this brief explicitly authorizes them.
- Never push, open a PR or merge. Commit policy: granular commits authorized here. The coordinator owns publication.
- Use only the ticket repo's offline ticket and document commands: `docket`, run in the main checkout /home/rpmessner/dev/utils/docket (see the `tickets` skill's Ticket tool rule). Never run a tracker's service verbs or start its units. Never run `docket question`, `docket hold`, `docket release` or `docket go` on the real repo from a build. Use a scratch repo for probes.
- Never run `hc` with `XDG_RUNTIME_DIR` changed.
- Start every terminal with `hc run --label ticket=docket-lqi.1 --label scratch=1` so retire can find it in any space.
- Never stop or restart herdr-core or quit Herdr. Never interrupt or kill a terminal you did not start. Terminal removal belongs to the coordinator: stop your own test sessions with `hc kill`, one plain command per line, and list their addresses in the report. Send only to your coordinator or your own authorized children.
- If a guard refuses a command, read the refusal. If it states the accepted form, use that form; otherwise do not route around it in any form, and report the exact command and refusal. Run `git commit` as its own command with `git -C <literal path>`, never chained after `cd` or other commands.
- A question for Ryan goes to the coordinator: `hc send t1fx "[docket-lqi.1 question] <question, options and recommendation>"`. Then wait for the answer in your own terminal; do not guess on anything that changes what gets built. Silence is not an answer.
- Write your report to /home/rpmessner/dev/utils/docket/builds/docket-lqi.1/report.md, not inside this worktree. Then run `hc send t1fx "[docket-lqi.1 report] /home/rpmessner/dev/utils/docket/builds/docket-lqi.1/report.md"`.
- If a report or question send is refused or fails, stay in this turn. Retry the same plain `hc send` every 3 minutes until delivered or 20 retries (one hour). Check `hc read` first if delivery is uncertain. Never use `--force`: it can answer the coordinator's dialog.
- After an hour of failed retries, stop and report the blocker locally with the retained report path or question.
- If the coordinator re-announces its address, use that address for subsequent questions and reports.

## Goal
A spec for running the docket window on macOS, with the questions only the owner can answer put to him, and the work cut into tickets. The owner approved the epic docket-lqi on 2026-12-14; a Mac (`work_mac`) is now reachable. Nothing is built in this ticket.


## Read first
- `AGENTS.md`; `tickets/docket-lqi.md` and `tickets/docket-lqi.1.md` in this worktree.
- `docs/specs/docket.md` (it lists macOS builds of the window as a non-goal: this spec changes that line) and `docs/specs/remote.md`.
- `crates/docket-platform/` in full and `crates/docket-platform/tests/boundary.rs` (read only): every Linux piece behind the boundary needs a counterpart or a stated absence.
- `crates/docket-window/` for input handling, fonts, captures (`shot.rs`), notifications and anything that assumes Hyprland or Wayland; `Cargo.toml` features (the CLI already installs on macOS with `--no-default-features`).
- GPUI's macOS support at the version pinned in `Cargo.lock`: read the pinned source in the cargo registry, do not rely on memory.


## Tickets
docket-lqi.1. Start with `docket update <id> --status in_progress` for each unclaimed ticket in /home/rpmessner/dev/utils/docket.
The coordinator creates new tickets in the main checkout and closes them after verification. Report discovered work rather than creating tickets here.

## Skills
- `tight-spec`, `design-pack` where a view helps, `to-tickets`. No code.

- `verify-before-claiming` before writing the report.
- `code-review` on your diff against ef4412100a67f01591d664a8adebcd3f123a2ff4: Standards then Spec (the tickets above), plus Risk for persistence, wire formats, public APIs, shared config or concurrency. Run axes in this session, without subagents. Fix Critical and Important findings, then re-run the gate.

## Decisions already made
- One window codebase; platform differences live in `docket-platform` behind the existing boundary.
- The window must work without Herdr on macOS as it does on Linux.
- The spec goes in `docs/specs/macos.md`, numbered requirements like `remote.md`, each with how it will be verified and whether that needs a real Mac.
- Decisions that are the owner's (config and state paths: macOS conventions or XDG; how it is launched and packaged; which shortcuts move to Command; how scratch captures are taken with no workspace rules; CI) are written as questions with a recommendation and sent to me in one message, not decided by you and not filed by you. Everything else you decide and record with the reason.
- Slices: the first slice must be the smallest thing the owner can run on the Mac and see (the window opens on real tickets there), then one capability per slice. List them in the report as proposed tickets (title, body, blockers); I file them.
- You may probe the Mac read-only if needed (`hc exec --on work_mac -- <read-only command>`), for tool versions only. Write nothing there. Record nothing about that machine except tool versions: no paths, host, account or repo names.


## Scope and boundaries
- Allowed: `docs/specs/macos.md`, the one non-goal line in `docs/specs/docket.md`. Nothing in `crates/`. Protected, do not change: lint tables, `guard/`, `scripts/`, `clippy.toml`, `deny.toml`, `rustfmt.toml`, `crates/docket-platform/tests/boundary.rs`.
- This repo is public: the other machine is only ever called `work_mac`.
- This is the owner's working desktop and several builds are running: no heavy builds are needed for this ticket; run the gate once at the end, `nice -n 19` and `CARGO_BUILD_JOBS=4`.
- Do not create, copy or edit ticket files other than through `docket` on your own ticket.


## Browser checks
None.

For a registered app, use `devserve`. It finds the app folder from anywhere in the worktree. If it lists several apps, choose the one under test. For user-facing work, start from this worktree with `DEVSERVE_OWNER=try-it-docket-lqi.1 devserve up`; otherwise use the launch owner docket-macspec. Confirm `devserve ls --json` shows this worktree and owner; report unit, URL, database and browser evidence. Report startup or ownership failure rather than improvising a server. For user-facing work, use `walkthrough` to write `builds/docket-lqi.1/walkthrough.json`, seed this preview and run `walkthrough record` against it. Leave the preview running for coordinator close-out; screenshots remain required.
For an unregistered app, use separate ports and a database unique to this worktree. Registration needs operator approval.

## Build loop
Send material blockers to the coordinator with `hc send`. Work until every done criterion holds. Hand off early only near the context limit (above about 85%), at a clean, green point, with a precise list of what remains; a table without its executor is not a stopping point. A partial report must say partial.

## Done when
- `docs/specs/macos.md` covers every item in the epic's list, each requirement with its verification.
- The owner questions are sent to me with recommendations.
- Proposed slice tickets are in the report.
- `nice -n 19 env CARGO_BUILD_JOBS=4 RUST_TEST_THREADS=4 scripts/gate.sh` exits 0.
- No `## Try it` is possible for a spec; say so in the report.

## Report back
At the standing-rules report path: what changed, evidence, review findings per axis (fixed and open), remaining work, commit SHA(s) if any, and final gate output. Include a `## Try it` block for user-facing work: preview unit, owner and URL; walkthrough JSON path; seed commands with preview database settings; recording command, result and video path. Then send the report path as specified above.
