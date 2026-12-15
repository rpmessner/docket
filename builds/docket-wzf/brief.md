# Brief: docket-wzf

## Standing rules
- You are a build session. Your coordinator is the Claude Code session in Herdr terminal t1fx. Read `hc --skill` before driving terminals.
- Work only in /home/rpmessner/dev/utils/docket-workapproval on feat/docket-wzf-work-approval. One writer per worktree. Start no child agents unless this brief explicitly authorizes them.
- Run one heavy command at a time (full suites, compiles, bundlers) under `nice -n 19`. Cap parallel jobs at about a quarter of the machine’s cores using the stack’s settings (e.g. `CARGO_BUILD_JOBS`, `RUST_TEST_THREADS`, `mix test --max-cases`, `-j`). Run focused tests while working, then the full gate once at the end.
- Never push, open a PR or merge. Commit policy: granular commits authorized here. The coordinator owns publication.
- Use only the ticket repo's offline ticket and document commands: `docket`, run in the main checkout /home/rpmessner/dev/utils/docket (see the `tickets` skill's Ticket tool rule). Never run a tracker's service verbs or start its units. Never run `docket question`, `docket hold`, `docket release` or `docket go` on the real repo from a build. Use a scratch repo for probes.
- Never run `hc` with `XDG_RUNTIME_DIR` changed.
- Start every terminal with `hc run --label ticket=docket-wzf --label scratch=1` so retire can find it in any space.
- Never stop or restart herdr-core or quit Herdr. Never interrupt or kill a terminal you did not start. Terminal removal belongs to the coordinator: stop your own test sessions with `hc kill`, one plain command per line, and list their addresses in the report. Send only to your coordinator or your own authorized children.
- If a guard refuses a command, read the refusal. If it states the accepted form, use that form; otherwise do not route around it in any form, and report the exact command and refusal. Run `git commit` as its own command with `git -C <literal path>`, never chained after `cd` or other commands.
- A question for Ryan goes to the coordinator: `hc send t1fx "[docket-wzf question] <question, options and recommendation>"`. Then wait for the answer in your own terminal; do not guess on anything that changes what gets built. Silence is not an answer.
- If work would change what a user sees beyond the Design section, stop. Send the coordinator a question describing what would change. Do not build it.
- Write your report to /home/rpmessner/dev/utils/docket/builds/docket-wzf/report.md, not inside this worktree. Then run `hc send t1fx "[docket-wzf report] /home/rpmessner/dev/utils/docket/builds/docket-wzf/report.md"`.
- If a report or question send is refused or fails, stay in this turn. Retry the same plain `hc send` every 3 minutes until delivered or 20 retries (one hour). Check `hc read` first if delivery is uncertain. Never use `--force`: it can answer the coordinator's dialog.
- After an hour of failed retries, stop and report the blocker locally with the retained report path or question.
- If the coordinator re-announces its address, use that address for subsequent questions and reports.

## Goal
A spec and a design pass, not the feature: what a ticket must say before it can ask the owner for approval on the Work approvals tab, how docket enforces that, and what the card shows. This round ends with a short spec, the owner's decisions on its open points, and rendered options of the card for him to pick from.


## Read first
- `AGENTS.md`; `tickets/docket-wzf.md` in this worktree (the owner's words, the proposed parts, the open decisions).
- How it went wrong: `tickets/docket-av0.md` and `builds/docket-av0/pr.md` in the main checkout `/home/rpmessner/dev/utils/docket`: a ticket titled as a badge change was approved on its title and its build stripped colour from 28 files.
- What exists: the Work approvals tab `crates/docket-window/src/go/` (rows for new tickets, awaiting approval, approved; what of the ticket body they show), the ticket record and `docket new` / `docket check` in `crates/docket-core` and `crates/docket-cli`, `docs/specs/docket.md` (Go, Backlog, New decisions), `docs/specs/design-approval.md` (the pattern to follow: a required shape, checked by docket, refused on the card with the gaps named).
- A sample of real tickets as agents write them: `ls tickets/ | tail -40` in the main checkout and read ten recent ones. Note which would have been clear to approve from a card and which not.
- The look: `builds/docket-jei/herdr-match.md` in the main checkout if present (the owner wants docket to match Herdr's look and to use colour that carries information).
- Skills: `tight-spec`, `grilling` (on yourself), `design-pack`, `writing-for-people`.


## Tickets
docket-wzf. Start with `docket update <id> --status in_progress` for each unclaimed ticket in /home/rpmessner/dev/utils/docket.
The coordinator creates new tickets in the main checkout and closes them after verification. Report discovered work rather than creating tickets here.

## Skills
None in this round: spec and renders. Name in the spec the seams the build round will test at (the ticket validator in core; the card in rendered input tests).

- `verify-before-claiming` before writing the report.
- `code-review` on your diff against 900cbd39c9d8ece066b5acd9f1af6af3d9dde0f3: Standards then Spec (the tickets above), plus Risk for persistence, wire formats, public APIs, shared config or concurrency. Run axes in this session, without subagents. Fix Critical and Important findings, then re-run the gate.

## Decisions already made
- Enforcement, not advice: a ticket missing the required parts cannot be approved from the card, and the card says what is missing, the way a design pull request without captures is refused.
- Candidate parts (the owner decides which are required): what changes for him; why now; what it touches and what it leaves alone; how he will know it worked; risk or cost; whether it changes how anything looks (which makes it a `design` ticket under `docs/specs/design-approval.md`).
- The parts are plain sections in the ticket body that an agent writes with `docket new --body` or dedicated flags; propose which. Tickets stay readable Markdown.
- Open points go to the owner one at a time through the coordinator, in the form `[docket-wzf question] <plain question> | options: ... | recommend: ... | why:`. At least: which parts are required and whether chores get a shorter form; refuse or flag; what happens to tickets already waiting; whether a ticket without the parts may be filed at all or only may not ask for approval. Do not decide these yourself; keep drafting what does not depend on them.
- Render the Work approvals card for a new ticket with the parts shown, in two or three layouts at 658 and 1198 wide, with made-up tickets: a complete one, one missing two parts (refused, gaps named), a chore, a design ticket. Use the existing offscreen capture harness with a throwaway spike. Write `/home/rpmessner/dev/utils/docket/builds/docket-wzf/design.html` with images in `design/` beside it (side by side, labelled, relative paths, no network scripts, made-up data), then send `[docket-wzf design] <path>` and wait.
- Write `docs/specs/work-approval.md` with the decisions (by question id), the validator's table of refusals, the card behaviour and a slice list.


## Scope and boundaries
- Allowed in this round: `docs/specs/work-approval.md`, a pointer line in `docs/specs/docket.md`, a render-only spike under `crates/docket-window/src/go/` (commit message says "spike for design pass" if committed), the page.
- Protected, do not change: lint tables, `guard/`, `scripts/`, `.github/`, `clippy.toml`, `deny.toml`, `rustfmt.toml`, `crates/docket-platform/tests/boundary.rs`, Cargo files.
- This is the owner's working desktop and other builds are running. Heavy commands one at a time, `nice -n 19` and `CARGO_BUILD_JOBS=4`. No ticket label on scratch terminals. Never drive, capture or close the owner's own window.
- Do not create, copy or edit ticket files other than through `docket` on your own ticket. No push, no pull request, no ticket close.


## Browser checks
Confirm every image path in `design.html` resolves. No preview service.

For a registered app, use `devserve`. It finds the app folder from anywhere in the worktree. If it lists several apps, choose the one under test. For user-facing work, start from this worktree with `DEVSERVE_OWNER=try-it-docket-wzf devserve up`; otherwise use the launch owner docket-workapproval. Confirm `devserve ls --json` shows this worktree and owner; report unit, URL, database and browser evidence. Report startup or ownership failure rather than improvising a server. For user-facing work, use `walkthrough` to write `builds/docket-wzf/walkthrough.json`, seed this preview and run `walkthrough record` against it. Leave the preview running for coordinator close-out; screenshots remain required.
For an unregistered app, use separate ports and a database unique to this worktree. Registration needs operator approval.

## Build loop
Send material blockers to the coordinator with `hc send`. Work until every done criterion holds. Hand off early only near the context limit (above about 85%), at a clean, green point, with a precise list of what remains; a table without its executor is not a stopping point. A partial report must say partial.

## Design
None: nothing a user sees changes.


## Done when
- The spec exists with every owner decision recorded by question id, and the report lists any still open.
- The page exists and the coordinator has the path.

## Report back
At the standing-rules report path: what changed, evidence, review findings per axis (fixed and open), remaining work, commit SHA(s) if any, and final gate output. Include a `## Try it` block for user-facing work: preview unit, owner and URL; walkthrough JSON path; seed commands with preview database settings; recording command, result and video path. Then send the report path as specified above.
