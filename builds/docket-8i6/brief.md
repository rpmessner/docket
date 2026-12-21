# Brief: docket-8i6

## Standing rules
- You are a build session. Your coordinator is the Claude Code session in Herdr terminal t1fx. Read `hc --skill` before driving terminals.
- Work only in ~/dev/utils/docket-epicspec on docs/docket-8i6-epic-coordinators. One writer per worktree. Start no child agents unless this brief explicitly authorizes them. Authorized without asking: the fresh test sessions this brief requires, as read-only interactive pi (`hc run --bg`, `--tools read --no-mcp --no-skills --no-context-files --no-session`) labelled `scratch=1` and `ticket=docket-8i6`, at most five at a time. No other child sessions.
- Run one heavy command at a time (full suites, compiles, bundlers) under `nice -n 19`. Cap parallel jobs at about a quarter of the machine’s cores using the stack’s settings (e.g. `CARGO_BUILD_JOBS`, `RUST_TEST_THREADS`, `mix test --max-cases`, `-j`). Run focused tests while working, then only the gates named under Done when for paths you touched. Builds never run the Python 3.9 check. Publish runs every gate.
- Never push, open a PR or merge. Commit policy: granular commits authorized here. The coordinator owns publication.
- Use only the ticket repo's offline ticket and document commands: `docket`, run in the main checkout ~/dev/utils/docket (see the `tickets` skill's Ticket tool rule). Never run a tracker's service verbs or start its units. Never run `docket question`, `docket hold`, `docket release` or `docket go` on the real repo from a build. Use a scratch repo for probes.
- Never run `hc` with `XDG_RUNTIME_DIR` changed.
- Start every terminal with `hc run --label ticket=docket-8i6 --label scratch=1` so retire can find it in any space.
- Never stop or restart herdr-core or quit Herdr. Never interrupt or kill a terminal you did not start. Terminal removal belongs to the coordinator: stop your own test sessions with `hc kill`, one plain command per line, and list their addresses in the report. Send only to your coordinator or your own authorized children.
- If a guard refuses a command, read the refusal. If it states the accepted form, use that form; otherwise do not route around it in any form, and report the exact command and refusal. Run `git commit` as its own command with `git -C <literal path>`, never chained after `cd` or other commands.
- A question for Ryan goes to the coordinator: `hc send t1fx "[docket-8i6 question] <question, options and recommendation>"`. Then wait for the answer in your own terminal; do not guess on anything that changes what gets built. Silence is not an answer.
- For `Design round: mockups only`, produce only `design-pack` views under ~/dev/utils/docket/builds/docket-8i6/ and throwaway prototype commits on this branch. Leave separate PNGs for every option in this worktree’s `.pi/design/TICKET/NAME/FILE.png`. Run `hc send t1fx "[docket-8i6 images] <folder and proposed option/change names>"` for the coordinator to publish images only. Wait for the `pr-assets` commit. Report the folder, option → change mapping and each pinned URL on its own `Image: https://github.com/OWNER/REPO/blob/FULL_COMMIT/TICKET/NAME/FILE.png?raw=true` line in evidence order. No product build or Try it.
- If work would change what a user sees beyond the Design section, stop. Send the coordinator a question describing what would change. The coordinator marks the ticket and re-asks. Do not build it or change labels to bypass review.
- Write your report to ~/dev/utils/docket/builds/docket-8i6/report.md, not inside this worktree. Then run `hc send t1fx "[docket-8i6 report] ~/dev/utils/docket/builds/docket-8i6/report.md"`.
- If a report or question send is refused or fails, stay in this turn. Retry the same plain `hc send` every 3 minutes until delivered or 20 retries (one hour). Check `hc read` first if delivery is uncertain. Never use `--force`: it can answer the coordinator's dialog.
- After an hour of failed retries, stop and report the blocker locally with the retained report path or question.
- If the coordinator re-announces its address, use that address for subsequent questions and reports.

## Goal
Finish the spec for one coordinator per initiative (docket-8i6) for the owner's approval: draw its design pack from the code and run a cold builder read. The spec is written; you do not change its owner decisions.


## Read first
- `AGENTS.md`; `docket show docket-8i6` in the main checkout `~/dev/utils/docket`; the spec `docs/specs/epic-coordinators.md` there (untracked; read it from the main checkout path).
- The `design-pack` skill (`~/.claude/skills/design-pack/SKILL.md`) and the `statechart` skill it names; the builder check in `~/.claude/skills/tight-spec/references/builder-check.md`.
- Today's code for "Now": coordinator resolution and labels (`crates/docket-core/src/coordinator.rs`, `coordinator/link.rs`, `coordinator/global.rs`, `herdr.rs`), notice routing (`crates/docket-core/src/question/delivery.rs`, `crates/docket-window/src/wake.rs`, `crates/docket-window/src/model.rs` routes), the queue (`docket ready --go --json`, `crates/docket-core/src/pickup.rs`), and `docs/specs/docket.md` decision 43 and the non-goals line that names "one coordinator per initiative". The skills side: `~/.agents/skills/dispatch/scripts/go-state.py`, `coordinator-start`, `closeout.py`, `launch.py`, and the stop hooks `~/.claude/hooks/stalled-go.py`. Read only; change nothing outside the pack. Base tip is b483e02.


## Tickets
docket-8i6. The coordinator has claimed the tickets. Do not change ticket status.
The coordinator creates new tickets in the main checkout and closes them after verification. Report discovered work rather than creating tickets here.

## Skills
- Not a code change. The pack's "Now" diagrams must be drawn from the code with the source named under each; "Proposed" marks every change.
- Parts: Data (skip test: no table changes; but say what record files or label sets change), State (the initiative coordinator lifecycle and merge queue tables in the spec, model-checked with `statechart` against the spec's rules), Flows (a ready notice, an Approved pull request through the merge queue, a ticket moved between epics, an ended coordinator), UI (the coordinator line and per-initiative indication: describe the states and copy only; pictures come from a later design round).
- Builder check: read the spec cold as a Rust and Python engineer who must plan it; list only the questions where a wrong guess would matter, ranked. Sort them as the reference says (answered already, minor, owner's). Put answers and minor calls into the spec, marked (agent call), and list the owner's questions in your report; do not ask the owner.

- `verify-before-claiming` before writing the report.
- `code-review` on your diff against b483e028a0ab0fcb42914678980eda34363110e5: Standards then Spec (the tickets above), plus Risk for persistence, wire formats, public APIs, shared config or concurrency. Run axes in this session, without subagents. Fix Critical and Important findings, then re-run the gate.

## Decisions already made
- The nine owner decisions in the spec are fixed. If the code shows one cannot work as written, say so in the report; do not change it.


## Scope and boundaries
- Write only `docs/specs/epic-coordinators.design.md` and edits to `docs/specs/epic-coordinators.md`, in the main checkout. They are untracked records there; commit nothing.
- No product code, no tickets, no questions to the owner, no hc messages except to me.
- Never push, open a pull request, close a ticket, or touch the owner's live window or records. If a guard blocks a command, ask me, never retry in another shape.
- Questions to me as `[docket-8i6 question] ...` with `hc send t1fx`.


## Browser checks
None.

For a registered app, use `devserve`. It finds the app folder from anywhere in the worktree. If it lists several apps, choose the one under test. For user-facing work, start from this worktree with `DEVSERVE_OWNER=try-it-docket-8i6 devserve up`; otherwise use the launch owner docket-epicspec. Confirm `devserve ls --json` shows this worktree and owner; report unit, URL, database and browser evidence. Report startup or ownership failure rather than improvising a server. For user-facing work, use `walkthrough` to write `builds/docket-8i6/walkthrough.json`, seed this preview and run `walkthrough record` against it. Leave the preview running for coordinator close-out; screenshots remain required.
For an unregistered app, use separate ports and a database unique to this worktree. Registration needs operator approval.

## Build loop
Send material blockers to the coordinator with `hc send`. Work until every done criterion holds. Hand off early only near the context limit (above about 85%), at a clean, green point, with a precise list of what remains; a table without its executor is not a stopping point. A partial report must say partial.

## Design
None: nothing a user sees changes.


## Done when
- The pack exists with every part drawn or skipped with its test, Mermaid that parses (check with the Mermaid CLI if installed), the spec updated with builder-check answers, and the report (what each pack part shows, the statechart result, the owner's questions from the builder check, ranked) is sent as `[docket-8i6 report] PATH`.

## Report back
Write one file at the standing-rules report path:
- Coordinator marked this brief `Small` under Done when: use the `pr` skill’s format only (Summary, Evidence, Merge Danger), then append `## Review notes` with findings per axis and anything unverified. The coordinator creates `pr.md`.
- Otherwise: what changed, evidence, review findings per axis (fixed and open), remaining work, commit SHA(s) if any, and final gate output.

For either format, include a `## Try it` block for user-facing work: preview unit, owner and URL; walkthrough JSON path; seed commands with preview database settings; recording command, result and video path. Then send the report path as specified above.
