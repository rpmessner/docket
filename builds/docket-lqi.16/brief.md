# Brief: docket-lqi.16

## Standing rules
- You are a build session. Your coordinator is the Claude Code session in Herdr terminal t1fx. Read `hc --skill` before driving terminals.
- Work only in ~/dev/utils/docket-macappearance on feat/docket-lqi.16-system-appearance. One writer per worktree. Start no child agents unless this brief explicitly authorizes them.
- Run one heavy command at a time (full suites, compiles, bundlers) under `nice -n 19`. Cap parallel jobs at about a quarter of the machine’s cores using the stack’s settings (e.g. `CARGO_BUILD_JOBS`, `RUST_TEST_THREADS`, `mix test --max-cases`, `-j`). Run focused tests while working, then the full gate once at the end.
- Never push, open a PR or merge. Commit policy: granular commits authorized here. The coordinator owns publication.
- Use only the ticket repo's offline ticket and document commands: `docket`, run in the main checkout ~/dev/utils/docket (see the `tickets` skill's Ticket tool rule). Never run a tracker's service verbs or start its units. Never run `docket question`, `docket hold`, `docket release` or `docket go` on the real repo from a build. Use a scratch repo for probes.
- Never run `hc` with `XDG_RUNTIME_DIR` changed.
- Start every terminal with `hc run --label ticket=docket-lqi.16 --label scratch=1` so retire can find it in any space.
- Never stop or restart herdr-core or quit Herdr. Never interrupt or kill a terminal you did not start. Terminal removal belongs to the coordinator: stop your own test sessions with `hc kill`, one plain command per line, and list their addresses in the report. Send only to your coordinator or your own authorized children.
- If a guard refuses a command, read the refusal. If it states the accepted form, use that form; otherwise do not route around it in any form, and report the exact command and refusal. Run `git commit` as its own command with `git -C <literal path>`, never chained after `cd` or other commands.
- A question for Ryan goes to the coordinator: `hc send t1fx "[docket-lqi.16 question] <question, options and recommendation>"`. Then wait for the answer in your own terminal; do not guess on anything that changes what gets built. Silence is not an answer.
- Write your report to ~/dev/utils/docket/builds/docket-lqi.16/report.md, not inside this worktree. Then run `hc send t1fx "[docket-lqi.16 report] ~/dev/utils/docket/builds/docket-lqi.16/report.md"`.
- If a report or question send is refused or fails, stay in this turn. Retry the same plain `hc send` every 3 minutes until delivered or 20 retries (one hour). Check `hc read` first if delivery is uncertain. Never use `--force`: it can answer the coordinator's dialog.
- After an hour of failed retries, stop and report the blocker locally with the retained report path or question.
- If the coordinator re-announces its address, use that address for subsequent questions and reports.

## Goal
On macOS the docket window follows the system light or dark appearance, including a change while it is open, and does not look for the Omarchy theme files. Requirement: `docs/specs/macos.md` M13.


## Read first
- `AGENTS.md`; `tickets/docket-lqi.16.md` and `tickets/docket-lqi.md` in this worktree; `docs/specs/macos.md` in full (M13 is yours; the rest tells you what not to build); `builds/docket-lqi.1/report.md` Round 2 (the slice table) and `builds/docket-lqi.2/report.md` (how the first slice was built and checked).
- `crates/docket-window/src/theme.rs` and where the palette is read (`rg -n 'omarchy|appearance|WindowAppearance|theme' crates`); the platform boundary for desktop theme lookup.


## Tickets
docket-lqi.16. Start with `docket update <id> --status in_progress` for each unclaimed ticket in ~/dev/utils/docket.
The coordinator creates new tickets in the main checkout and closes them after verification. Report discovered work rather than creating tickets here.

## Skills
- `tdd` through the platform boundary on Linux wherever the behaviour can be expressed there; macOS-only tests are `cfg(target_os = "macos")` and run on the hosted Mac job (`.github/workflows/macos.yml`, read only).
- This machine cannot compile for macOS. You do not push. When you want a hosted Mac run, commit and send me `[docket-lqi.16 push request] <what you want checked>`; I push your branch (its name triggers the workflow) and send back the result. Batch your requests: a run takes several minutes.

- `verify-before-claiming` before writing the report.
- `code-review` on your diff against ea9ef12f677fba1a61ea8a9ca5c19265b242c379: Standards then Spec (the tickets above), plus Risk for persistence, wire formats, public APIs, shared config or concurrency. Run axes in this session, without subagents. Fix Critical and Important findings, then re-run the gate.

## Decisions already made
- The first Mac window works: it opens and draws text on `work_mac` at ea9ef12. It was blank at first because GPUI's macOS text system needs the `font-kit` feature (docket-lqi.21); the hosted job never draws to a screen, so it cannot catch that kind of fault. Do not present a hosted run as evidence of what the owner sees.
- Owner rule (docket-q-bf2aaa3c4a54e7fe): builds never open or capture a window on the Mac and never contact `work_mac`. The interactive check is the owner's: your report ends with one exact step for him there (what to run in the docket checkout on that machine, what he should see).
- One window crate. OS calls, target selection and native event translation stay in `docket-platform` behind the existing boundary. Linux behaviour does not change and the Linux gate passes untouched.
- Theme source is chosen at the platform boundary: Linux keeps the Omarchy lookup with its fallback, macOS uses the system appearance with the fallback palettes. As data, not `cfg` in the view code.
- Appearance changes arrive as an event and repaint; states (light, dark) are explicit.
- Pull request 154 (docket-2cn, open) derives secondary and closed tones in `theme.rs`, and 158 (docket-av0) changed which roles use colour: touch only where the palette comes from, not how tones are derived or used. Expect a small merge with 154.
- docket-lqi.15 (fonts, title bar) runs now: do not touch fonts or window options.
- The owner step compares light and dark after switching the system appearance with the window open.


## Scope and boundaries
- Allowed: `crates/docket-platform/` (not its boundary test), `crates/docket-window/`, `crates/docket-cli/` where the slice needs it, `docs/specs/macos.md` for corrections found while building, `docs/platform.md`, `README.md`.
- Sibling Mac builds run now, each in its own area: docket-lqi.3 (folders), docket-lqi.6 (file watching), docket-lqi.7 (protected reads), docket-lqi.9 (dates), docket-lqi.12 (Command keys), docket-lqi.13 (Graph gestures). Stay inside your slice; if you need a shared helper another slice also needs, tell me before writing it.
- Protected, do not change: lint tables, `guard/`, `scripts/`, `.github/`, `clippy.toml`, `deny.toml`, `rustfmt.toml`, `crates/docket-platform/tests/boundary.rs`, Cargo files. If a Cargo or `deny.toml` line must change, stop and send me the exact line. Functions stay under the lint limit of 100 lines.
- This repo is public: the other machine is only ever `work_mac`; nothing about it goes in any file.
- This is the owner's working desktop and several builds are running. Heavy commands one at a time, `nice -n 19` and `CARGO_BUILD_JOBS=4`; focused tests while working, the full gate once at the end. No ticket label on scratch terminals. Never drive, capture or close the owner's own window.
- Do not create, copy or edit ticket files other than through `docket` on your own ticket. No push, no pull request, no ticket close. Merge `origin/feat/docket-dnc.37.3-split-desk` before your final gate; ask me if a sibling's merged change collides.


## Browser checks
None.

For a registered app, use `devserve`. It finds the app folder from anywhere in the worktree. If it lists several apps, choose the one under test. For user-facing work, start from this worktree with `DEVSERVE_OWNER=try-it-docket-lqi.16 devserve up`; otherwise use the launch owner docket-macappearance. Confirm `devserve ls --json` shows this worktree and owner; report unit, URL, database and browser evidence. Report startup or ownership failure rather than improvising a server. For user-facing work, use `walkthrough` to write `builds/docket-lqi.16/walkthrough.json`, seed this preview and run `walkthrough record` against it. Leave the preview running for coordinator close-out; screenshots remain required.
For an unregistered app, use separate ports and a database unique to this worktree. Registration needs operator approval.

## Build loop
Send material blockers to the coordinator with `hc send`. Work until every done criterion holds. Hand off early only near the context limit (above about 85%), at a clean, green point, with a precise list of what remains; a table without its executor is not a stopping point. A partial report must say partial.

## Done when
- The behaviour in the Goal is tested, with the macOS tests green on a hosted run you asked me for (give the run's result in the report).
- What could not be checked without a screen is listed as such.
- A `## Try it` block: the one exact owner step on `work_mac`.
- `nice -n 19 env CARGO_BUILD_JOBS=4 RUST_TEST_THREADS=4 scripts/gate.sh` exits 0.

## Report back
At the standing-rules report path: what changed, evidence, review findings per axis (fixed and open), remaining work, commit SHA(s) if any, and final gate output. Include a `## Try it` block for user-facing work: preview unit, owner and URL; walkthrough JSON path; seed commands with preview database settings; recording command, result and video path. Then send the report path as specified above.
