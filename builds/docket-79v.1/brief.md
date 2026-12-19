# Brief: docket-79v.1

## Standing rules
- You are a build session. Your coordinator is the Claude Code session in Herdr terminal t1fx. Read `hc --skill` before driving terminals.
- Work only in ~/dev/utils/docket-ticketform on feat/docket-79v.1-ticket-form. One writer per worktree. Start no child agents unless this brief explicitly authorizes them. Authorized without asking: the fresh test sessions this brief requires, as read-only interactive pi (`hc run --bg`, `--tools read --no-mcp --no-skills --no-context-files --no-session`) labelled `scratch=1` and `ticket=docket-79v.1`, at most five at a time. No other child sessions.
- Run one heavy command at a time (full suites, compiles, bundlers) under `nice -n 19`. Cap parallel jobs at about a quarter of the machine’s cores using the stack’s settings (e.g. `CARGO_BUILD_JOBS`, `RUST_TEST_THREADS`, `mix test --max-cases`, `-j`). Run focused tests while working, then the full gate once at the end.
- Never push, open a PR or merge. Commit policy: granular commits authorized here. The coordinator owns publication.
- Use only the ticket repo's offline ticket and document commands: `docket`, run in the main checkout ~/dev/utils/docket (see the `tickets` skill's Ticket tool rule). Never run a tracker's service verbs or start its units. Never run `docket question`, `docket hold`, `docket release` or `docket go` on the real repo from a build. Use a scratch repo for probes.
- Never run `hc` with `XDG_RUNTIME_DIR` changed.
- Start every terminal with `hc run --label ticket=docket-79v.1 --label scratch=1` so retire can find it in any space.
- Never stop or restart herdr-core or quit Herdr. Never interrupt or kill a terminal you did not start. Terminal removal belongs to the coordinator: stop your own test sessions with `hc kill`, one plain command per line, and list their addresses in the report. Send only to your coordinator or your own authorized children.
- If a guard refuses a command, read the refusal. If it states the accepted form, use that form; otherwise do not route around it in any form, and report the exact command and refusal. Run `git commit` as its own command with `git -C <literal path>`, never chained after `cd` or other commands.
- A question for Ryan goes to the coordinator: `hc send t1fx "[docket-79v.1 question] <question, options and recommendation>"`. Then wait for the answer in your own terminal; do not guess on anything that changes what gets built. Silence is not an answer.
- For `Design round: mockups only`, produce only `design-pack` views under ~/dev/utils/docket/builds/docket-79v.1/ and throwaway prototype commits on this branch. Leave separate PNGs for every option in this worktree’s `.pi/design/TICKET/NAME/FILE.png`. Run `hc send t1fx "[docket-79v.1 images] <folder and proposed option/change names>"` for the coordinator to publish images only. Wait for the `pr-assets` commit. Report the folder, option → change mapping and each pinned URL on its own `Image: https://github.com/OWNER/REPO/blob/FULL_COMMIT/TICKET/NAME/FILE.png?raw=true` line in evidence order. No product build or Try it.
- If work would change what a user sees beyond the Design section, stop. Send the coordinator a question describing what would change. The coordinator marks the ticket and re-asks. Do not build it or change labels to bypass review.
- Write your report to ~/dev/utils/docket/builds/docket-79v.1/report.md, not inside this worktree. Then run `hc send t1fx "[docket-79v.1 report] ~/dev/utils/docket/builds/docket-79v.1/report.md"`.
- If a report or question send is refused or fails, stay in this turn. Retry the same plain `hc send` every 3 minutes until delivered or 20 retries (one hour). Check `hc read` first if delivery is uncertain. Never use `--force`: it can answer the coordinator's dialog.
- After an hour of failed retries, stop and report the blocker locally with the retained report path or question.
- If the coordinator re-announces its address, use that address for subsequent questions and reports.

## Goal
Three changes to the ticket form, chosen by the owner in the process check (question docket-q-b7a29bbe65677737): a short form for bugs and chores; a way to say the owner already specified a look, so no mockup round is needed; and a stated reason when Approve is refused over the form.


## Read first
- `AGENTS.md`; `docket show docket-79v.1` and `docket question show docket-q-b7a29bbe65677737` in the main checkout `~/dev/utils/docket`.
- `crates/docket-core/src/work_approval.rs` (the seven headings and the proposal-complete check), `crates/docket-core/src/design_review.rs`, `crates/docket-core/src/pickup.rs` (needs_design), `crates/docket-cli/src/catalog.rs` and `main.rs` (the refusal text for `docket new`), the Work approvals Approve path in `crates/docket-window/src/go/`. `docs/specs/docket.md` for the ticket form. Base tip is c97e4ad.
- The `tdd` skill; `state-machine-skeleton` in `principles` if you touch pickup.


## Tickets
docket-79v.1. The coordinator has claimed the tickets. Do not change ticket status.
The coordinator creates new tickets in the main checkout and closes them after verification. Report discovered work rather than creating tickets here.

## Skills
- Short form. For type `bug` and `chore`, the required headings are For you, How to check and Visual change, in that order; the other four are optional and, when present, keep their order. Features, tasks and epics keep all seven. The refusal text for `docket new` lists only what that type requires. Existing tickets stay valid.
- Specified look. `## Visual change` accepts a third answer. Exact shape: first line `Specified`, then one or more Markdown quote lines (`> ...`) holding the owner's own words; an empty or missing quote is refused. Such a ticket must not carry the `design` label (refuse the combination), is not `needs_design` in pickup (it is picked up like a non-design ticket), and `docket show --json` gains `visual` (`no`, `yes`, `specified`) and `visual_quote` (the quote text or null). Tell me the final JSON shape before your final gate: the skills launcher and publish step will read it, and `docket ready --go --json` must not change shape for existing consumers (adding fields to `show` is fine; do not add or rename keys in `ready`, `pull show` or `guard paths`).
- Refusal reason. When Approve in Work approvals is refused because the form is incomplete, the window shows which headings are missing, using the existing inline notice or error text of that view (no new control, no layout change at rest). Find the silent path first with a failing window test: an incomplete ticket, press Approve, expect a visible reason naming the heading. The CLI's `docket go <id> --owner` refusal must name them too (check; fix if not). Tests use a scratch store only.
- Table-driven tests: type by headings present, expecting accept or the exact missing list; the three Visual change answers by label; pickup for each.
- Update the help text, `docket --skill` if it describes the form, and the README's ticket form passage.

- `verify-before-claiming` before writing the report.
- `code-review` on your diff against c97e4ad283d778c0daca5cf33da11e0f904546dd: Standards then Spec (the tickets above), plus Risk for persistence, wire formats, public APIs, shared config or concurrency. Run axes in this session, without subagents. Fix Critical and Important findings, then re-run the gate.

## Decisions already made
- The marker is a ticket-body answer, not a label or flag, so it is written once with the ticket and reads plainly to the owner.
- A quote is required; this build cannot verify who wrote it and must not claim to. No approval is implied by it: the ticket still needs the owner's go-ahead.
- The Design line below is the launcher's fixed form: the only visible change is a refusal sentence in an existing notice.


## Scope and boundaries
- Allowed: the files above, their tests, help and docs.
- Running beside you: notices (docket-79v.3, `crates/docket-core/src/question/delivery.rs`) and a README pass (docket-yqz, the window section of `README.md`). Keep your README edit to the ticket form passage and tell me its line range.
- Never push, open a pull request, close a ticket, or touch the owner's live window or records. Made-up data only. Do not use broad `git restore` or `git checkout` of paths; if a guard blocks a command, ask me, never retry in another shape. Do not copy ticket files into the worktree.
- After merging the tip, check for helpers left without callers and needless `crate::kit::` qualifications; warnings are denied.
- Questions to me as `[docket-79v.1 question] ...` with `hc send t1fx`.


## Browser checks
None.

For a registered app, use `devserve`. It finds the app folder from anywhere in the worktree. If it lists several apps, choose the one under test. For user-facing work, start from this worktree with `DEVSERVE_OWNER=try-it-docket-79v.1 devserve up`; otherwise use the launch owner docket-ticketform. Confirm `devserve ls --json` shows this worktree and owner; report unit, URL, database and browser evidence. Report startup or ownership failure rather than improvising a server. For user-facing work, use `walkthrough` to write `builds/docket-79v.1/walkthrough.json`, seed this preview and run `walkthrough record` against it. Leave the preview running for coordinator close-out; screenshots remain required.
For an unregistered app, use separate ports and a database unique to this worktree. Registration needs operator approval.

## Build loop
Send material blockers to the coordinator with `hc send`. Work until every done criterion holds. Hand off early only near the context limit (above about 85%), at a clean, green point, with a precise list of what remains; a table without its executor is not a stopping point. A partial report must say partial.

## Design
None: nothing a user sees changes.


## Done when
- `CARGO_BUILD_JOBS=2 RUST_TEST_THREADS=3 nice -n 19 scripts/gate.sh` exits 0 after merging `origin/feat/docket-dnc.37.3-split-desk`, the worktree is clean and committed, and the report (what changed, the final shapes with examples, the failing tests before the fix, the table of form cases, review, Not verified, a Try it for the owner) is sent as `[docket-79v.1 report] PATH`.

## Report back
At the standing-rules report path: what changed, evidence, review findings per axis (fixed and open), remaining work, commit SHA(s) if any, and final gate output. Include a `## Try it` block for user-facing work: preview unit, owner and URL; walkthrough JSON path; seed commands with preview database settings; recording command, result and video path. Then send the report path as specified above.
