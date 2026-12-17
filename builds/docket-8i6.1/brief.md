# Brief: docket-8i6.1

## Standing rules
- You are a build session. Your coordinator is the Claude Code session in Herdr terminal t1fx. Read `hc --skill` before driving terminals.
- Work only in ~/dev/utils/docket-scoped on feat/docket-8i6.1-scoped-coordinators. One writer per worktree. Start no child agents unless this brief explicitly authorizes them. Authorized without asking: the fresh test sessions this brief requires, as read-only interactive pi (`hc run --bg`, `--tools read --no-mcp --no-skills --no-context-files --no-session`) labelled `scratch=1` and `ticket=docket-8i6.1`, at most five at a time. No other child sessions.
- Run one heavy command at a time (full suites, compiles, bundlers) under `nice -n 19`. Cap parallel jobs at about a quarter of the machine’s cores using the stack’s settings (e.g. `CARGO_BUILD_JOBS`, `RUST_TEST_THREADS`, `mix test --max-cases`, `-j`). Run focused tests while working, then only the gates named under Done when for paths you touched. Builds never run the Python 3.9 check. Publish runs every gate.
- Never push, open a PR or merge. Commit policy: granular commits authorized here. The coordinator owns publication.
- Use only the ticket repo's offline ticket and document commands: `docket`, run in the main checkout ~/dev/utils/docket (see the `tickets` skill's Ticket tool rule). Never run a tracker's service verbs or start its units. Never run `docket question`, `docket hold`, `docket release` or `docket go` on the real repo from a build. Use a scratch repo for probes.
- Never run `hc` with `XDG_RUNTIME_DIR` changed.
- Start every terminal with `hc run --label ticket=docket-8i6.1 --label scratch=1` so retire can find it in any space.
- Never stop or restart herdr-core or quit Herdr. Never interrupt or kill a terminal you did not start. Terminal removal belongs to the coordinator: stop your own test sessions with `hc kill`, one plain command per line, and list their addresses in the report. Send only to your coordinator or your own authorized children.
- If a guard refuses a command, read the refusal. If it states the accepted form, use that form; otherwise do not route around it in any form, and report the exact command and refusal. Run `git commit` as its own command with `git -C <literal path>`, never chained after `cd` or other commands.
- A question for Ryan goes to the coordinator: `hc send t1fx "[docket-8i6.1 question] <question, options and recommendation>"`. Then wait for the answer in your own terminal; do not guess on anything that changes what gets built. Silence is not an answer.
- For `Design round: mockups only`, produce only `design-pack` views under ~/dev/utils/docket/builds/docket-8i6.1/ and throwaway prototype commits on this branch. Leave separate PNGs for every option in this worktree’s `.pi/design/TICKET/NAME/FILE.png`. Run `hc send t1fx "[docket-8i6.1 images] <folder and proposed option/change names>"` for the coordinator to publish images only. Wait for the `pr-assets` commit. Report the folder, option → change mapping and each pinned URL on its own `Image: https://github.com/OWNER/REPO/blob/FULL_COMMIT/TICKET/NAME/FILE.png?raw=true` line in evidence order. No product build or Try it.
- If work would change what a user sees beyond the Design section, stop. Send the coordinator a question describing what would change. The coordinator marks the ticket and re-asks. Do not build it or change labels to bypass review.
- Write your report to ~/dev/utils/docket/builds/docket-8i6.1/report.md, not inside this worktree. Then run `hc send t1fx "[docket-8i6.1 report] ~/dev/utils/docket/builds/docket-8i6.1/report.md"`.
- If a report or question send is refused or fails, stay in this turn. Retry the same plain `hc send` every 3 minutes until delivered or 20 retries (one hour). Check `hc read` first if delivery is uncertain. Never use `--force`: it can answer the coordinator's dialog.
- After an hour of failed retries, stop and report the blocker locally with the retained report path or question.
- If the coordinator re-announces its address, use that address for subsequent questions and reports.

## Goal
Build docket-8i6.1: coordinator scope as part of identity, and scoped queues, so later tickets can route notices per initiative.


## Read first
- `AGENTS.md`; `docket show docket-8i6.1` and `docket show docket-8i6` in the main checkout `~/dev/utils/docket`.
- The approved spec `docs/specs/epic-coordinators.md` (decisions 1, 2, 9, 12 and the Builder check notes "Scope is part of identity" and "Partition work, not capacity") and its pack `docs/specs/epic-coordinators.design.md` (Data and State sections), both in the main checkout (untracked there; read them by that path).
- `docs/specs/docket.md` decision 43 (coordinator roles, conflicts, recovery).
- Code: `crates/docket-core/src/coordinator.rs`, `coordinator/link.rs`, `coordinator/global.rs`, `herdr.rs`, `pickup.rs`, `capacity.rs`, the stalled board, and the CLI for `ready` and `stalled`.


## Tickets
docket-8i6.1. The coordinator has claimed the tickets. Do not change ticket status.
The coordinator creates new tickets in the main checkout and closes them after verification. Report discovered work rather than creating tickets here.

## Skills
- `tdd` at the existing CLI tests with a fake `hc` (the coordinator and stalled test seams): write the acceptance cases first.
- Follow the repo's state machine rule (`docket-fsm`) if coordinator link states change.

- `verify-before-claiming` before writing the report.
- `code-review` on your diff against 8cc5b271ede83050559e3d2d737efe80f75e5e5e: Standards then Spec (the tickets above), plus Risk for persistence, wire formats, public APIs, shared config or concurrency. Run axes in this session, without subagents. Fix Critical and Important findings, then re-run the gate.

## Decisions already made
- An initiative is a top-level epic; tickets resolve to it through parents, including the epic itself; tickets with no top-level epic belong to the repo coordinator.
- Label `scope=<epic id>` beside `role=coordinator`; no scope means the repo coordinator; a malformed scope is an error and never grants repo authority.
- At most one live coordinator per scope per checkout; two for one scope is a conflict for that scope only; the others keep working.
- `docket ready --go --json` and `docket stalled --json` gain `--scope <epic id>` and `--scope repo`. Repo scope is every approved ticket not under a live initiative coordinator. One snapshot for scope and coverage. Unscoped output is byte-identical to today's (pin with a test against current output).
- Capacity stays global and per repo, never per scope.


## Scope and boundaries
- Branch `feat/docket-8i6.1-scoped-coordinators` in worktree `~/dev/utils/docket-scoped`, from the integration tip. Commit there; never push or open a pull request.
- No notice routing changes (docket-8i6.2), no window changes, no skills or dotfiles changes. Expose what those need (a function giving a ticket's initiative and the live coordinator for a scope) and name it in your report.
- Questions to me as `[docket-8i6.1 question] ...` with `hc send t1fx`. If a guard blocks a command, ask me.


## Browser checks
None.

For a registered app, use `devserve`. It finds the app folder from anywhere in the worktree. If it lists several apps, choose the one under test. For user-facing work, start from this worktree with `DEVSERVE_OWNER=try-it-docket-8i6.1 devserve up`; otherwise use the launch owner docket-scoped. Confirm `devserve ls --json` shows this worktree and owner; report unit, URL, database and browser evidence. Report startup or ownership failure rather than improvising a server. For user-facing work, use `walkthrough` to write `builds/docket-8i6.1/walkthrough.json`, seed this preview and run `walkthrough record` against it. Leave the preview running for coordinator close-out; screenshots remain required.
For an unregistered app, use separate ports and a database unique to this worktree. Registration needs operator approval.

## Build loop
Send material blockers to the coordinator with `hc send`. Work until every done criterion holds. Hand off early only near the context limit (above about 85%), at a clean, green point, with a precise list of what remains; a table without its executor is not a stopping point. A partial report must say partial.

## Design
None: nothing a user sees changes.


## Done when
- Tests cover: scoped and repo ready lists with a repo coordinator and two scoped ones; unscoped output unchanged; per-scope conflict; missing and malformed scope; epic-itself and nested-epic resolution; stalled scoped the same way.
- `nice -n 19 env CARGO_BUILD_JOBS=3 RUST_TEST_THREADS=3 scripts/gate.sh` exits 0; a review against the spec; report sent as `[docket-8i6.1 report] PATH`.

## Report back
Write one file at the standing-rules report path:
- Coordinator marked this brief `Small` under Done when: use the `pr` skill’s format only (Summary, Evidence, Merge Danger), then append `## Review notes` with findings per axis and anything unverified. The coordinator creates `pr.md`.
- Otherwise: what changed, evidence, review findings per axis (fixed and open), remaining work, commit SHA(s) if any, and final gate output.

For either format, include a `## Try it` block for user-facing work: preview unit, owner and URL; walkthrough JSON path; seed commands with preview database settings; recording command, result and video path. Then send the report path as specified above.
