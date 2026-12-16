# Brief: docket-79v.2

## Standing rules
- You are a build session. Your coordinator is the Claude Code session in Herdr terminal t1fx. Read `hc --skill` before driving terminals.
- Work only in ~/dev/utils/docket-ownrequest on feat/docket-79v.2-own-request. One writer per worktree. Start no child agents unless this brief explicitly authorizes them. Authorized without asking: the fresh test sessions this brief requires, as read-only interactive pi (`hc run --bg`, `--tools read --no-mcp --no-skills --no-context-files --no-session`) labelled `scratch=1` and `ticket=docket-79v.2`, at most five at a time. No other child sessions.
- Run one heavy command at a time (full suites, compiles, bundlers) under `nice -n 19`. Cap parallel jobs at about a quarter of the machine’s cores using the stack’s settings (e.g. `CARGO_BUILD_JOBS`, `RUST_TEST_THREADS`, `mix test --max-cases`, `-j`). Run focused tests while working, then only the gates named under Done when for paths you touched. Builds never run the Python 3.9 check. Publish runs every gate.
- Never push, open a PR or merge. Commit policy: granular commits authorized here. The coordinator owns publication.
- Use only the ticket repo's offline ticket and document commands: `docket`, run in the main checkout ~/dev/utils/docket (see the `tickets` skill's Ticket tool rule). Never run a tracker's service verbs or start its units. Never run `docket question`, `docket hold`, `docket release` or `docket go` on the real repo from a build. Use a scratch repo for probes.
- Never run `hc` with `XDG_RUNTIME_DIR` changed.
- Start every terminal with `hc run --label ticket=docket-79v.2 --label scratch=1` so retire can find it in any space.
- Never stop or restart herdr-core or quit Herdr. Never interrupt or kill a terminal you did not start. Terminal removal belongs to the coordinator: stop your own test sessions with `hc kill`, one plain command per line, and list their addresses in the report. Send only to your coordinator or your own authorized children.
- If a guard refuses a command, read the refusal. If it states the accepted form, use that form; otherwise do not route around it in any form, and report the exact command and refusal. Run `git commit` as its own command with `git -C <literal path>`, never chained after `cd` or other commands.
- A question for Ryan goes to the coordinator: `hc send t1fx "[docket-79v.2 question] <question, options and recommendation>"`. Then wait for the answer in your own terminal; do not guess on anything that changes what gets built. Silence is not an answer.
- For `Design round: mockups only`, produce only `design-pack` views under ~/dev/utils/docket/builds/docket-79v.2/ and throwaway prototype commits on this branch. Leave separate PNGs for every option in this worktree’s `.pi/design/TICKET/NAME/FILE.png`. Run `hc send t1fx "[docket-79v.2 images] <folder and proposed option/change names>"` for the coordinator to publish images only. Wait for the `pr-assets` commit. Report the folder, option → change mapping and each pinned URL on its own `Image: https://github.com/OWNER/REPO/blob/FULL_COMMIT/TICKET/NAME/FILE.png?raw=true` line in evidence order. No product build or Try it.
- If work would change what a user sees beyond the Design section, stop. Send the coordinator a question describing what would change. The coordinator marks the ticket and re-asks. Do not build it or change labels to bypass review.
- Write your report to ~/dev/utils/docket/builds/docket-79v.2/report-r2.md, not inside this worktree. Then run `hc send t1fx "[docket-79v.2 report] ~/dev/utils/docket/builds/docket-79v.2/report-r2.md"`.
- If a report or question send is refused or fails, stay in this turn. Retry the same plain `hc send` every 3 minutes until delivered or 20 retries (one hour). Check `hc read` first if delivery is uncertain. Never use `--force`: it can answer the coordinator's dialog.
- After an hour of failed retries, stop and report the blocker locally with the retained report path or question.
- If the coordinator re-announces its address, use that address for subsequent questions and reports.

## Goal
Build "your own requests start approved" as the owner picked it: option Group. The session the owner types into files a ticket with one command that quotes his message; the ticket starts approved, marked "from your message", and Work approvals shows such tickets in a group of their own with the quote and Undo.


## Read first
- `AGENTS.md`; `docket show docket-79v.2` (with its note from the dotfiles coordinator: hard constraints), the answered question `docket question show docket-q-1155ac1c0aab18a9`, and the proposal `builds/docket-79v.2/spec.md`, all in the main checkout `~/dev/utils/docket`. The spec is what the owner read beside the pictures: build it as written. The mockup round's report is `builds/docket-79v.2/report.md`; its branch is gone, write the code fresh.
- The pictures on the `pr-assets` branch at commit 2452355: `docket-79v.2/own-request-658/group.png` and `own-request-1198/group.png`.
- `crates/docket-core/src/work_approval.rs`, the go marks and their history, `docket go <id> --owner`, `crates/docket-core/src/pickup.rs`, Work approvals in `crates/docket-window/src/go/view/`, `docs/specs/docket.md` and `docs/specs/work-approval.md` on approval. The `verify-merge` skill in `.claude/skills/` for how this repo treats roles: a flag is an assertion, not identity. `tdd`; `state-machine-skeleton` in `principles`. Base tip is eec288a.


## Tickets
docket-79v.2. The coordinator has claimed the tickets. Do not change ticket status.
The coordinator creates new tickets in the main checkout and closes them after verification. Report discovered work rather than creating tickets here.

## Skills
- State machine first. The lifecycle in the spec's table (not filed; approved from a message, waiting out the interval; approved and startable; building or unknown, Undo locked; parked by Undo; later approved by the owner) is declared with `docket_fsm::machine!` as states, events and refusals, with an exhaustive table test over every state and event pair against an independent allowlist, as the message store does. Behaviour hangs off that table.
- The one way in: `docket new ... --owner-request TEXT`, at creation only. Refused: a blank quote; an incomplete proposal; an epic; any existing ticket; no `HC_TERMINAL_ID` (without Herdr the special form is refused and ordinary filing works). No other command, flag, import or edit can produce this approval; write a test that tries each write path (`update`, `go` without the owner flag, `triage`, body and label edits, a hand-edited ticket file with the quote pasted in) and shows none grants it.
- The record: the exact quote, the filing terminal and the time, written once in the local approval history outside the ticket file, never edited, kept after Undo. Approval is published only with its matching record; a ticket file claiming the source without the record is not approved. `go.by` is `owner_request` in `docket ready --go --json`; no key is added or renamed in `ready`, `pull show` or `guard paths` (still exactly eight top-level keys). If you find you need a new guard path or key, stop and ask me first: the dotfiles coordinator must be told before that shape changes.
- The 30-second interval: such a ticket is not startable until 30 seconds after filing, enforced in pickup (what `ready --go` reports) as well as in the notice, and visible on the row as a countdown or "starts in N s" using an existing text style. Time comes from an injected clock in tests; no sleeps.
- Undo: available until a build starts; parks the ticket in Backlog even under an approved epic, stops pickup, keeps the history, shows a receipt. Locked with a stated reason when a build is running or its state is unknown. Recheck under the write lock so a stale click cannot undo a later owner approval or a claim.
- The window, option Group: a "Started from your message" group above Approved with its count; each row has the title, the quote in the owner's words (long quotes wrap, never truncate), the ticket number, who filed it and when, the state (waiting, starts in N s, Building · Undo locked) and Undo. The marker colour is the one in the picture and is not a status colour. Check row bounds do not change on hover or focus (add the rows to the `row_reflow` table) and Tab reaches Undo.
- This build does not implement or weaken any guard. The requirement on dotfiles (only a live session labelled as the owner's chat session, in its own main checkout, may run the form) is theirs; state it in the help text and the spec in `docs/specs/`.
- Update `docket new --help`, `docket --skill`, the README (one short passage) and `docs/specs/work-approval.md`.

- `verify-before-claiming` before writing the report.
- `code-review` on your diff against eec288ad173d71fe8b76806ec5befa78499f0633: Standards then Spec (the tickets above), plus Risk for persistence, wire formats, public APIs, shared config or concurrency. Run axes in this session, without subagents. Fix Critical and Important findings, then re-run the gate.

## Decisions already made
- Group, not Inline. The 30-second interval is in. Never interrupt a build.
- The source is "from your message", never the owner's own click; counts of owner approvals do not include it.
- Agents, including you, never use the owner flag or write an approval record against the real store. Scratch stores only, and made-up data.


## Scope and boundaries
- Allowed: the approval core and its store, `docket new`, pickup, Work approvals, their tests, help and docs.
- Running beside you: a specs update (docket-zoy) editing `docs/specs/docket.md`, `work-approval.md` and `pull-approval.md`. In `work-approval.md` add one new section and touch nothing else; tell me its heading.
- After merging the tip, check for helpers left without callers and needless `crate::kit::` qualifications; warnings are denied.
- Never push, open a pull request, close a ticket, or touch the owner's live window or records. Do not use broad `git restore` or `git checkout` of paths; if a guard blocks a command, ask me, never retry in another shape. Do not copy ticket files into the worktree.
- Questions to me as `[docket-79v.2 question] ...` with `hc send t1fx`.


## Browser checks
None.

For a registered app, use `devserve`. It finds the app folder from anywhere in the worktree. If it lists several apps, choose the one under test. For user-facing work, start from this worktree with `DEVSERVE_OWNER=try-it-docket-79v.2 devserve up`; otherwise use the launch owner docket-ownrequest. Confirm `devserve ls --json` shows this worktree and owner; report unit, URL, database and browser evidence. Report startup or ownership failure rather than improvising a server. For user-facing work, use `walkthrough` to write `builds/docket-79v.2/walkthrough.json`, seed this preview and run `walkthrough record` against it. Leave the preview running for coordinator close-out; screenshots remain required.
For an unregistered app, use separate ports and a database unique to this worktree. Registration needs operator approval.

## Build loop
Send material blockers to the coordinator with `hc send`. Work until every done criterion holds. Hand off early only near the context limit (above about 85%), at a clean, green point, with a precise list of what remains; a table without its executor is not a stopping point. A partial report must say partial.

## Design
docket-79v.2 docket-q-1155ac1c0aab18a9 5a94195915f58abf741efdce17c964f82b6e28fc34a6947036896694d620edeb Group


## Done when
- `CARGO_BUILD_JOBS=2 RUST_TEST_THREADS=3 nice -n 19 scripts/gate.sh` exits 0 after merging `origin/feat/docket-dnc.37.3-split-desk`, the worktree is clean and committed, before and after captures through `Request::Shot` are saved in the main checkout under `builds/docket-79v.2/evidence/own-request-658/{before,after}.png` and `builds/docket-79v.2/evidence/own-request-1198/{before,after}.png` with the same realistic made-up day as the mockups, and the report (the state table, every write path tried and refused, the JSON shapes with examples, anything different from the picture, what dotfiles must enforce, review, Not verified, a Try it for the owner) is sent as `[docket-79v.2 report] PATH`.

## Report back
Write one file at the standing-rules report path:
- Coordinator marked this brief `Small` under Done when: use the `pr` skill’s format only (Summary, Evidence, Merge Danger), then append `## Review notes` with findings per axis and anything unverified. The coordinator creates `pr.md`.
- Otherwise: what changed, evidence, review findings per axis (fixed and open), remaining work, commit SHA(s) if any, and final gate output.

For either format, include a `## Try it` block for user-facing work: preview unit, owner and URL; walkthrough JSON path; seed commands with preview database settings; recording command, result and video path. Then send the report path as specified above.
