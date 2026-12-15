# Brief: docket-tsq

## Standing rules
- You are a build session. Your coordinator is the Claude Code session in Herdr terminal t1fx. Read `hc --skill` before driving terminals.
- Work only in /home/rpmessner/dev/utils/docket-blockedgo on fix/docket-tsq-blocked-go. One writer per worktree. Start no child agents unless this brief explicitly authorizes them. Authorized without asking: the fresh test sessions this brief requires, as read-only interactive pi (`hc run --bg`, `--tools read --no-mcp --no-skills --no-context-files --no-session`) labelled `scratch=1` and `ticket=docket-tsq`, at most five at a time. No other child sessions.
- Run one heavy command at a time (full suites, compiles, bundlers) under `nice -n 19`. Cap parallel jobs at about a quarter of the machine’s cores using the stack’s settings (e.g. `CARGO_BUILD_JOBS`, `RUST_TEST_THREADS`, `mix test --max-cases`, `-j`). Run focused tests while working, then the full gate once at the end.
- Never push, open a PR or merge. Commit policy: granular commits authorized here. The coordinator owns publication.
- Use only the ticket repo's offline ticket and document commands: `docket`, run in the main checkout /home/rpmessner/dev/utils/docket (see the `tickets` skill's Ticket tool rule). Never run a tracker's service verbs or start its units. Never run `docket question`, `docket hold`, `docket release` or `docket go` on the real repo from a build. Use a scratch repo for probes.
- Never run `hc` with `XDG_RUNTIME_DIR` changed.
- Start every terminal with `hc run --label ticket=docket-tsq --label scratch=1` so retire can find it in any space.
- Never stop or restart herdr-core or quit Herdr. Never interrupt or kill a terminal you did not start. Terminal removal belongs to the coordinator: stop your own test sessions with `hc kill`, one plain command per line, and list their addresses in the report. Send only to your coordinator or your own authorized children.
- If a guard refuses a command, read the refusal. If it states the accepted form, use that form; otherwise do not route around it in any form, and report the exact command and refusal. Run `git commit` as its own command with `git -C <literal path>`, never chained after `cd` or other commands.
- A question for Ryan goes to the coordinator: `hc send t1fx "[docket-tsq question] <question, options and recommendation>"`. Then wait for the answer in your own terminal; do not guess on anything that changes what gets built. Silence is not an answer.
- For `Design round: mockups only`, produce only `design-pack` views under /home/rpmessner/dev/utils/docket/builds/docket-tsq/ and throwaway prototype commits on this branch. Leave separate PNGs for every option in this worktree’s `.pi/design/TICKET/NAME/FILE.png`. Run `hc send t1fx "[docket-tsq images] <folder and proposed option/change names>"` for the coordinator to publish images only. Wait for the `pr-assets` commit. Report the folder, option → change mapping and each pinned URL on its own `Image: https://github.com/OWNER/REPO/blob/FULL_COMMIT/TICKET/NAME/FILE.png?raw=true` line in evidence order. No product build or Try it.
- If work would change what a user sees beyond the Design section, stop. Send the coordinator a question describing what would change. The coordinator marks the ticket and re-asks. Do not build it or change labels to bypass review.
- Write your report to /home/rpmessner/dev/utils/docket/builds/docket-tsq/report.md, not inside this worktree. Then run `hc send t1fx "[docket-tsq report] /home/rpmessner/dev/utils/docket/builds/docket-tsq/report.md"`.
- If a report or question send is refused or fails, stay in this turn. Retry the same plain `hc send` every 3 minutes until delivered or 20 retries (one hour). Check `hc read` first if delivery is uncertain. Never use `--force`: it can answer the coordinator's dialog.
- After an hour of failed retries, stop and report the blocker locally with the retained report path or question.
- If the coordinator re-announces its address, use that address for subsequent questions and reports.

## Goal
Build docket-tsq: an approved (Go) ticket that is blocked by an open dependency stops being reported as stalled; it is accounted for by that dependency and shown as waiting on it. Today `docket stalled` lists it and `docket hold --waits-on` refuses a blocked ticket, so coordinators cannot account for it (seen with docket-4bo.16 and with the skills ticket sk-h7n).


## Read first
- `AGENTS.md`; the ticket (`docket show docket-tsq` in the main checkout `/home/rpmessner/dev/utils/docket`); the stalled rules in `docs/specs/docket.md`.
- `crates/docket-cli/src/stalled.rs` and the core function behind it; how `docket ready --go --json` computes `pickup`; where the window's stalled count and Stalled list come from (`crates/docket-window/src/go/`); how holds are accounted for today, as the model to follow.
- The consumer on the skills side: `~/dev/utils/skills/skills/dispatch/scripts/go-state.py` (its `go_outside_queue` rows) and `~/.claude/hooks/stalled-go.py` (read only; do not edit either).


## Tickets
docket-tsq. Start with `docket update <id> --status in_progress` for each unclaimed ticket in /home/rpmessner/dev/utils/docket.
The coordinator creates new tickets in the main checkout and closes them after verification. Report discovered work rather than creating tickets here.

## Skills
- `tdd` at the core seam (a store with Go marks and dependencies): blocked by an open ticket that itself has Go and is not parked: not stalled, reason names the blocker; blocker closed: ready as today; blocker in Backlog, deferred or without Go: reported, naming the parked blocker; a chain: only the root can be stalled; a cycle or a missing blocker: reported, never silently accounted.
- CLI JSON test for the named kind; a headless window test that the stalled count and list agree with the CLI.
- `verify-before-claiming` and `code-review` (Standards, Spec, Risk) before the report.

- `verify-before-claiming` before writing the report.
- `code-review` on your diff against 86b7fa1461e1aaced386c443807f9809827cf7df: Standards then Spec (the tickets above), plus Risk for persistence, wire formats, public APIs, shared config or concurrency. Run axes in this session, without subagents. Fix Critical and Important findings, then re-run the gate.

## Decisions already made
- Propose the kind name and JSON field to me with `hc send` BEFORE implementing (starting point: the same field holds use, with kind `blocked` and the blocker's ID); I relay it to the skills coordinator.
- `docket hold` keeps refusing blocked tickets.
- The window shows such a ticket under the existing wording for waiting work ("Waiting on" with the blocker's ID and title); no new section, colours or controls. If you find this cannot be done without changing how the window looks beyond that text, stop and tell me.


## Scope and boundaries
- Allowed: the stalled computation in `crates/docket-core`, `crates/docket-cli/src/stalled.rs` and the ready/pickup JSON if needed, the window's stalled list text, tests, `skill.txt` and the spec paragraph.
- Protected, do not change: lint tables, `guard/`, `scripts/`, `.github/`, `clippy.toml`, `deny.toml`, `rustfmt.toml`, `crates/docket-platform/tests/boundary.rs`, Cargo files.
- This is the owner's working desktop and other builds are running. Heavy commands one at a time, `nice -n 19`, `CARGO_BUILD_JOBS=4`, `RUST_TEST_THREADS=4`. No ticket label on scratch terminals. Never drive, capture or close the owner's own window.
- Do not create, copy or edit ticket files. No push, no pull request, no ticket close. Questions to me with `hc send`.


## Browser checks
None.

For a registered app, use `devserve`. It finds the app folder from anywhere in the worktree. If it lists several apps, choose the one under test. For user-facing work, start from this worktree with `DEVSERVE_OWNER=try-it-docket-tsq devserve up`; otherwise use the launch owner docket-blockedgo. Confirm `devserve ls --json` shows this worktree and owner; report unit, URL, database and browser evidence. Report startup or ownership failure rather than improvising a server. For user-facing work, use `walkthrough` to write `builds/docket-tsq/walkthrough.json`, seed this preview and run `walkthrough record` against it. Leave the preview running for coordinator close-out; screenshots remain required.
For an unregistered app, use separate ports and a database unique to this worktree. Registration needs operator approval.

## Build loop
Send material blockers to the coordinator with `hc send`. Work until every done criterion holds. Hand off early only near the context limit (above about 85%), at a clean, green point, with a precise list of what remains; a table without its executor is not a stopping point. A partial report must say partial.

## Design
None: nothing a user sees changes.


## Done when
- `scripts/gate.sh` exits 0, the worktree is clean, and the report (Try it, a "For skills" section with the kind and fields, review, Not verified, commits) is sent as `[docket-tsq report] PATH`.

## Report back
At the standing-rules report path: what changed, evidence, review findings per axis (fixed and open), remaining work, commit SHA(s) if any, and final gate output. Include a `## Try it` block for user-facing work: preview unit, owner and URL; walkthrough JSON path; seed commands with preview database settings; recording command, result and video path. Then send the report path as specified above.
