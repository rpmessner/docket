# Brief: docket-y88

## Standing rules
- You are a build session. Your coordinator is the Claude Code session in Herdr terminal t1fx. Read `hc --skill` before driving terminals.
- Work only in ~/dev/utils/docket-inbox on feat/docket-y88-inbox. One writer per worktree. Start no child agents unless this brief explicitly authorizes them. Authorized without asking: the fresh test sessions this brief requires, as read-only interactive pi (`hc run --bg`, `--tools read --no-mcp --no-skills --no-context-files --no-session`) labelled `scratch=1` and `ticket=docket-y88`, at most five at a time. No other child sessions.
- Run one heavy command at a time (full suites, compiles, bundlers) under `nice -n 19`. Cap parallel jobs at about a quarter of the machine’s cores using the stack’s settings (e.g. `CARGO_BUILD_JOBS`, `RUST_TEST_THREADS`, `mix test --max-cases`, `-j`). Run focused tests while working, then the full gate once at the end.
- Never push, open a PR or merge. Commit policy: granular commits authorized here. The coordinator owns publication.
- Use only the ticket repo's offline ticket and document commands: `docket`, run in the main checkout ~/dev/utils/docket (see the `tickets` skill's Ticket tool rule). Never run a tracker's service verbs or start its units. Never run `docket question`, `docket hold`, `docket release` or `docket go` on the real repo from a build. Use a scratch repo for probes.
- Never run `hc` with `XDG_RUNTIME_DIR` changed.
- Start every terminal with `hc run --label ticket=docket-y88 --label scratch=1` so retire can find it in any space.
- Never stop or restart herdr-core or quit Herdr. Never interrupt or kill a terminal you did not start. Terminal removal belongs to the coordinator: stop your own test sessions with `hc kill`, one plain command per line, and list their addresses in the report. Send only to your coordinator or your own authorized children.
- If a guard refuses a command, read the refusal. If it states the accepted form, use that form; otherwise do not route around it in any form, and report the exact command and refusal. Run `git commit` as its own command with `git -C <literal path>`, never chained after `cd` or other commands.
- A question for Ryan goes to the coordinator: `hc send t1fx "[docket-y88 question] <question, options and recommendation>"`. Then wait for the answer in your own terminal; do not guess on anything that changes what gets built. Silence is not an answer.
- For `Design round: mockups only`, produce only `design-pack` views under ~/dev/utils/docket/builds/docket-y88/ and throwaway prototype commits on this branch. Leave separate PNGs for every option in this worktree’s `.pi/design/TICKET/NAME/FILE.png`. Run `hc send t1fx "[docket-y88 images] <folder and proposed option/change names>"` for the coordinator to publish images only. Wait for the `pr-assets` commit. Report the folder, option → change mapping and each pinned URL on its own `Image: https://github.com/OWNER/REPO/blob/FULL_COMMIT/TICKET/NAME/FILE.png?raw=true` line in evidence order. No product build or Try it.
- If work would change what a user sees beyond the Design section, stop. Send the coordinator a question describing what would change. The coordinator marks the ticket and re-asks. Do not build it or change labels to bypass review.
- Write your report to ~/dev/utils/docket/builds/docket-y88/report-r2.md, not inside this worktree. Then run `hc send t1fx "[docket-y88 report] ~/dev/utils/docket/builds/docket-y88/report-r2.md"`.
- If a report or question send is refused or fails, stay in this turn. Retry the same plain `hc send` every 3 minutes until delivered or 20 retries (one hour). Check `hc read` first if delivery is uncertain. Never use `--force`: it can answer the coordinator's dialog.
- After an hour of failed retries, stop and report the blocker locally with the retained report path or question.
- If the coordinator re-announces its address, use that address for subsequent questions and reports.

## Goal
Build the owner's pick, **Inbox**: a place where what agents tell the owner collects. The owner: "maybe we can have like an inbox or something that lets you read answers from agents and dismiss them or save them". Two parts, in this order, as separate commits: (1) the record and command: an agent files a message with `docket message new`; one Markdown file per message under `<git common dir>/docket/messages/`, shared by worktrees; states Unread, Read, Saved, Dismissed, with dismissed ones deleted after 30 days. (2) the window: a new first Decisions tab, Inbox, with the unread count as its badge; Inbox, Saved and Dismissed views; a list of titles above a reader; Mark unread, Dismiss, Save, Restore, Undo; the owner's own question quoted above the answer.


## Read first
- `AGENTS.md`; the ticket (`docket show docket-y88` in the main checkout `~/dev/utils/docket`); the round's report `builds/docket-y88/report.md` (what the prototype did and found; the prototype branch is gone, build it properly).
- The round's proposal, which the owner read beside the pictures: `builds/docket-y88/spec.md` (rules and command) and `builds/docket-y88/plan.md` (data, state chart, flow) in the main checkout; the round's `report.md`. The picked pictures: `~/dev/utils/docket-assets/docket-y88/<change>/tab.png` for `inbox-658`, `inbox-1198`, `inbox-saved-658`, `inbox-saved-1198`.
- How questions and steps are stored, replayed and listed (`crates/docket-core/src/question/`, `repository/store/steps.rs`), `crates/docket-fsm` (the house state-machine macro: declare the message machine with it), the CLI's question commands as the pattern for `message`, and the Decisions tabs in `crates/docket-window/src/`.
- `docs/specs/docket.md`: add the message record and its decisions there in the same style.
- The dispatch skill's `closeout.md` on design builds (evidence folders, captures).


## Tickets
docket-y88. Start with `docket update <id> --status in_progress` for each unclaimed ticket in ~/dev/utils/docket.
The coordinator creates new tickets in the main checkout and closes them after verification. Report discovered work rather than creating tickets here.

## Skills
- Part 1 tests first, in core and CLI: the state machine as a table (every state and event, including refused ones: an agent can file but never change state; only the owner role opens, saves, dismisses, restores; Restore returns to Read or Saved, whichever it left; expiry after 30 days deletes the file); filing validates title, body and that at least a ticket or the owner's quoted question is given; the file format round-trips; two worktrees see the same messages; a corrupt file is reported, never silently dropped.
- CLI: `docket message new --from NAME [--ticket ID] [--asked TEXT] --title TEXT (--body TEXT | --body-file PATH|-) [--evidence REF]...`, `docket message ls [--json]`, `docket message show ID [--json]`. State changes are owner actions made in the window; if a CLI verb for them is needed for tests, it takes the same `--owner` assertion the question commands use. Help pages in the house style with examples.
- Do not change the JSON shapes of `docket pull show` (exactly five keys) or `docket guard paths` (exactly eight top-level keys): other repos' guards parse them. If protecting message files from agent edits needs a new guard path, stop and tell me first; I must warn the dotfiles coordinator before that shape changes.
- Part 2 tests first, at the window's input-test seam: the Inbox tab is first and its badge counts unread only; opening a message marks it read, scanning titles does not; Dismiss and Save move it and show the shared receipt with Undo; Saved and Dismissed views; Restore; Mark unread; a thirty-line message with a table and a code block scrolls inside the reader and never pushes the list or actions out; keyboard: Tab order, arrows in the list, Enter opens, Escape closes; 658, 1198 and the minimum pane with a 120-character title and `docket-dnc.37.17`.
- Evidence fixture as in the pictures: thirty made-up messages from four made-up agents, five unread, three saved, one open that quotes the owner's question.
- Nothing in the inbox blocks work: no hold, no stalled count, no Go effect. The footer and Work approvals counts are unchanged.
- Evidence for the pull request: whole-window offscreen captures before and after, same made-up data, one folder per change in `builds/docket-y88/evidence/<change>/{before,after}.png` (main checkout), change names exactly: `inbox-658`, `inbox-1198`, `inbox-saved-658`, `inbox-saved-1198`. Compare your after pictures with the picked ones and list every visible difference in the report.
- A measuring test at the narrowest pane, 658 and 1198 with 160-character titles and the longest ticket number (`docket-dnc.37.17`): no text crosses its row or container, enters a neighbouring column, or is cut without an ellipsis in its own cell.
- Run `ux-critique` on the captures; `verify-before-claiming`; `code-review` (Standards, Spec, Risk).

- `verify-before-claiming` before writing the report.
- `code-review` on your diff against a5f7de3d12923a8e0ec0ad565f48a89f28c9bf8f: Standards then Spec (the tickets above), plus Risk for persistence, wire formats, public APIs, shared config or concurrency. Run axes in this session, without subagents. Fix Critical and Important findings, then re-run the gate.

## Decisions already made
- Option picked: Inbox (docket-q-89c27a7be9404517). The rules in the question's ask are decided: what qualifies as a message, the four states, 30 days for dismissed, and "Waiting on you" under Work approvals stays as it is.
- Messages are a record in docket, not a view of a live terminal; docket must work without Herdr; no scrollback import.
- A message never asks for a decision and never replaces a question or a step.
- Use the Rail kit for every control; the tab row keeps the top-bar tab idiom merged in pull request 244 for selection.
- The owner is also considering splitting the coordinator from the session he talks to; a coordinator with no chat must be able to say everything it needs through this record, so keep the body full Markdown and evidence links first-class.
- Use the Rail kit (`crates/docket-window/src/kit.rs`, merged) for any control you touch.
- If the picked picture and a rule in core disagree, stop and ask me.


## Scope and boundaries
- Allowed: a new `message` module in `crates/docket-core/src/`, its CLI command in `crates/docket-cli/src/`, a new Inbox view in `crates/docket-window/src/` plus the one-line addition to the Decisions tab row, `docs/specs/docket.md`, tests.
- Protected, do not change: lint tables, `guard/`, `scripts/`, `.github/`, `clippy.toml`, `deny.toml`, `rustfmt.toml`, `crates/docket-platform/tests/boundary.rs`, Cargo files.
- This is the owner's working desktop and several other builds are running. Heavy commands one at a time, `nice -n 19`, `CARGO_BUILD_JOBS=2`, `RUST_TEST_THREADS=2`. No ticket label on scratch terminals. Never drive, capture or close the owner's own window; captures are offscreen with made-up data only.
- The tip is a5f7de3. Running beside you: the footer (docket-4kb.15), step cards and pull request details (docket-4kb.17), a Graph menu fix (docket-4kb.23). You own the new message record, its command and the Inbox tab; you add one tab to the Decisions tab row and otherwise stay out of the other tabs' files. Merge the integration branch before you start and again before your final captures. Take captures through the normal capture path (`Request::Shot`, the `capture_motion` guard at `server.rs:22`). Combined gates failed four times today on leftovers after merges: after merging the tip, check for helpers left without callers, `crate::kit::` qualifications where `kit` is imported, and the Decisions tab order test.
- Do not create, copy or edit ticket files. No push, no pull request, no ticket close. Questions to me with `hc send`.


## Browser checks
None.

For a registered app, use `devserve`. It finds the app folder from anywhere in the worktree. If it lists several apps, choose the one under test. For user-facing work, start from this worktree with `DEVSERVE_OWNER=try-it-docket-y88 devserve up`; otherwise use the launch owner docket-inbox. Confirm `devserve ls --json` shows this worktree and owner; report unit, URL, database and browser evidence. Report startup or ownership failure rather than improvising a server. For user-facing work, use `walkthrough` to write `builds/docket-y88/walkthrough.json`, seed this preview and run `walkthrough record` against it. Leave the preview running for coordinator close-out; screenshots remain required.
For an unregistered app, use separate ports and a database unique to this worktree. Registration needs operator approval.

## Build loop
Send material blockers to the coordinator with `hc send`. Work until every done criterion holds. Hand off early only near the context limit (above about 85%), at a clean, green point, with a precise list of what remains; a table without its executor is not a stopping point. A partial report must say partial.

## Design
docket-y88 docket-q-89c27a7be9404517 a9ce0a64b84563d32c555e16be7736c51ea5a6a30b12092d51b36399f1589328 Inbox


## Done when
- `scripts/gate.sh` exits 0 after merging `origin/feat/docket-dnc.37.3-split-desk`, the worktree is clean and committed, evidence is in place, and the report (what changed, differences from the pick, review, Not verified, a Try it for the owner) is sent as `[docket-y88 report] PATH`.

## Report back
At the standing-rules report path: what changed, evidence, review findings per axis (fixed and open), remaining work, commit SHA(s) if any, and final gate output. Include a `## Try it` block for user-facing work: preview unit, owner and URL; walkthrough JSON path; seed commands with preview database settings; recording command, result and video path. Then send the report path as specified above.
