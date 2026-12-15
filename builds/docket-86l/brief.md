# Brief: docket-86l

## Standing rules
- You are a build session. Your coordinator is the Claude Code session in Herdr terminal t1fx. Read `hc --skill` before driving terminals.
- Work only in /home/rpmessner/dev/utils/docket-designapproval on feat/docket-86l-design-approval-spec. One writer per worktree. Start no child agents unless this brief explicitly authorizes them.
- Run one heavy command at a time (full suites, compiles, bundlers) under `nice -n 19`. Cap parallel jobs at about a quarter of the machine’s cores using the stack’s settings (e.g. `CARGO_BUILD_JOBS`, `RUST_TEST_THREADS`, `mix test --max-cases`, `-j`). Run focused tests while working, then the full gate once at the end.
- Never push, open a PR or merge. Commit policy: granular commits authorized here. The coordinator owns publication.
- Use only the ticket repo's offline ticket and document commands: `docket`, run in the main checkout /home/rpmessner/dev/utils/docket (see the `tickets` skill's Ticket tool rule). Never run a tracker's service verbs or start its units. Never run `docket question`, `docket hold`, `docket release` or `docket go` on the real repo from a build. Use a scratch repo for probes.
- Never run `hc` with `XDG_RUNTIME_DIR` changed.
- Start every terminal with `hc run --label ticket=docket-86l --label scratch=1` so retire can find it in any space.
- Never stop or restart herdr-core or quit Herdr. Never interrupt or kill a terminal you did not start. Terminal removal belongs to the coordinator: stop your own test sessions with `hc kill`, one plain command per line, and list their addresses in the report. Send only to your coordinator or your own authorized children.
- If a guard refuses a command, read the refusal. If it states the accepted form, use that form; otherwise do not route around it in any form, and report the exact command and refusal. Run `git commit` as its own command with `git -C <literal path>`, never chained after `cd` or other commands.
- A question for Ryan goes to the coordinator: `hc send t1fx "[docket-86l question] <question, options and recommendation>"`. Then wait for the answer in your own terminal; do not guess on anything that changes what gets built. Silence is not an answer.
- Write your report to /home/rpmessner/dev/utils/docket/builds/docket-86l/report.md, not inside this worktree. Then run `hc send t1fx "[docket-86l report] /home/rpmessner/dev/utils/docket/builds/docket-86l/report.md"`.
- If a report or question send is refused or fails, stay in this turn. Retry the same plain `hc send` every 3 minutes until delivered or 20 retries (one hour). Check `hc read` first if delivery is uncertain. Never use `--force`: it can answer the coordinator's dialog.
- After an hour of failed retries, stop and report the blocker locally with the retained report path or question.
- If the coordinator re-announces its address, use that address for subsequent questions and reports.

## Goal
A spec, not code: how docket records that the owner approved a design, how that gates dispatch of a design ticket, and how a pull request that changes what the window draws is flagged when it has no captures. The owner decides the open points; then the work is cut into tickets.


## Read first
- `AGENTS.md`; `tickets/docket-86l.md` in this worktree (the owner's words, the three parts, the open decisions).
- How it went wrong, so the spec prevents exactly this: `builds/docket-av0/brief.md`, `builds/docket-av0/pr.md` (a colour sweep across 28 files under a badge title, disclosed in one line under "Not verified"), `tickets/docket-jei.md`.
- What exists: `docs/specs/docket.md` (questions, steps, Go, pickup states in `docket ready --go --json`), `docs/specs/pull-approval.md` (the single approval record being built in docket-uj3: reuse its ideas, do not fork them), `crates/docket-core/src/question/` (kinds, evidence, `approves`), `crates/docket-core/src/pull/sent_back.rs` (how a pull request is already flagged on its card).
- Sibling work: docket-1ob (pull request cards show images) and, in the skills repo, sk-77y: the launcher will refuse to start a user-visible change without the owner's recorded answer on design images, and closeout will refuse a pull request without embedded captures. The skills coordinator needs from this spec: which record, which field marks "design approved", how images are attached. Write that as a short section titled "Contract for the launcher" that can be read alone.
- Skills: `tight-spec`, `domain-modeling` (the glossary), `grilling` yourself on each decision, `to-tickets` for the slice list.


## Tickets
docket-86l. Start with `docket update <id> --status in_progress` for each unclaimed ticket in /home/rpmessner/dev/utils/docket.
The coordinator creates new tickets in the main checkout and closes them after verification. Report discovered work rather than creating tickets here.

## Skills
None: this is a spec. `tight-spec` drives it; `to-tickets` shapes the slice list.

- `verify-before-claiming` before writing the report.
- `code-review` on your diff against 747a92354c80a3a4f39d05d542bff2e43dc9ca21: Standards then Spec (the tickets above), plus Risk for persistence, wire formats, public APIs, shared config or concurrency. Run axes in this session, without subagents. Fix Critical and Important findings, then re-run the gate.

## Decisions already made
The spec must settle:
1. What a design change is. Candidates: a label on the ticket set at filing; any diff under the window's drawing code; both (label gates dispatch, paths gate the pull request). Small fixes must not be blocked: say how a build declares "no visible change" and how that claim is checked (for example the rendered-capture tests show no pixel difference).
2. The design approval record: a question kind or a flag on an existing kind, its evidence (images or a page), what "approved" means (owner, accept, for this ticket, for these images: an approval does not survive a change to the proposal, like the pull request head rule), and where images live.
3. Dispatch gate: what `docket ready` and `docket ready --go --json` report for a design ticket without the answer (a pickup state with a reason), with the state machine as a table.
4. Pull request gate: what is checked (captures present in the body, the design approval named, visual changes stated in the Summary), where the result shows (the card, before Approve), and whether it refuses or warns. Recommend one.
5. How the question card shows the proposal (shares image drawing with docket-1ob).
6. What agents may and may not do: agents never record a design approval.

How to work:
- Draft `docs/specs/design-approval.md`. For every point the owner must decide, do not decide it yourself: send the coordinator one question at a time in the form `[docket-86l question] <plain question> | options: ... | recommend: ... | why:`; the coordinator files it for the owner and relays the answer. Keep drafting what does not depend on it.
- End the spec with a slice list (each slice small enough for one build, with its acceptance) and the launcher contract section.


## Scope and boundaries
- Allowed: `docs/specs/design-approval.md`, a pointer line in `docs/specs/docket.md`, `GLOSSARY.md` if the repo has one. No Rust, no tests, no ticket files (report the slices; the coordinator files them).
- Protected, do not change: everything else.
- No push, no pull request, no ticket close: the coordinator does those.


## Browser checks
None.

For a registered app, use `devserve`. It finds the app folder from anywhere in the worktree. If it lists several apps, choose the one under test. For user-facing work, start from this worktree with `DEVSERVE_OWNER=try-it-docket-86l devserve up`; otherwise use the launch owner docket-designapproval. Confirm `devserve ls --json` shows this worktree and owner; report unit, URL, database and browser evidence. Report startup or ownership failure rather than improvising a server. For user-facing work, use `walkthrough` to write `builds/docket-86l/walkthrough.json`, seed this preview and run `walkthrough record` against it. Leave the preview running for coordinator close-out; screenshots remain required.
For an unregistered app, use separate ports and a database unique to this worktree. Registration needs operator approval.

## Build loop
Send material blockers to the coordinator with `hc send`. Work until every done criterion holds. Hand off early only near the context limit (above about 85%), at a clean, green point, with a precise list of what remains; a table without its executor is not a stopping point. A partial report must say partial.

## Done when
- The spec answers the six points with the owner's decisions recorded by question id, has the state table, the launcher contract and the slice list.
- The report lists every decision still open.

## Report back
At the standing-rules report path: what changed, evidence, review findings per axis (fixed and open), remaining work, commit SHA(s) if any, and final gate output. Include a `## Try it` block for user-facing work: preview unit, owner and URL; walkthrough JSON path; seed commands with preview database settings; recording command, result and video path. Then send the report path as specified above.
