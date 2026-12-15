# Brief: docket-4bo.12

## Standing rules
- You are a build session. Your coordinator is the Claude Code session in Herdr terminal t1fx. Read `hc --skill` before driving terminals.
- Work only in /home/rpmessner/dev/utils/docket-farpulls on feat/docket-4bo.12-far-pull-approvals. One writer per worktree. Start no child agents unless this brief explicitly authorizes them.
- Run one heavy command at a time (full suites, compiles, bundlers) under `nice -n 19`. Cap parallel jobs at about a quarter of the machine’s cores using the stack’s settings (e.g. `CARGO_BUILD_JOBS`, `RUST_TEST_THREADS`, `mix test --max-cases`, `-j`). Run focused tests while working, then the full gate once at the end.
- Never push, open a PR or merge. Commit policy: granular commits authorized here. The coordinator owns publication.
- Use only the ticket repo's offline ticket and document commands: `docket`, run in the main checkout /home/rpmessner/dev/utils/docket (see the `tickets` skill's Ticket tool rule). Never run a tracker's service verbs or start its units. Never run `docket question`, `docket hold`, `docket release` or `docket go` on the real repo from a build. Use a scratch repo for probes.
- Never run `hc` with `XDG_RUNTIME_DIR` changed.
- Start every terminal with `hc run --label ticket=docket-4bo.12 --label scratch=1` so retire can find it in any space.
- Never stop or restart herdr-core or quit Herdr. Never interrupt or kill a terminal you did not start. Terminal removal belongs to the coordinator: stop your own test sessions with `hc kill`, one plain command per line, and list their addresses in the report. Send only to your coordinator or your own authorized children.
- If a guard refuses a command, read the refusal. If it states the accepted form, use that form; otherwise do not route around it in any form, and report the exact command and refusal. Run `git commit` as its own command with `git -C <literal path>`, never chained after `cd` or other commands.
- A question for Ryan goes to the coordinator: `hc send t1fx "[docket-4bo.12 question] <question, options and recommendation>"`. Then wait for the answer in your own terminal; do not guess on anything that changes what gets built. Silence is not an answer.
- If work would change what a user sees beyond the Design section, stop. Send the coordinator a question describing what would change. Do not build it.
- Write your report to /home/rpmessner/dev/utils/docket/builds/docket-4bo.12/report.md, not inside this worktree. Then run `hc send t1fx "[docket-4bo.12 report] /home/rpmessner/dev/utils/docket/builds/docket-4bo.12/report.md"`.
- If a report or question send is refused or fails, stay in this turn. Retry the same plain `hc send` every 3 minutes until delivered or 20 retries (one hour). Check `hc read` first if delivery is uncertain. Never use `--force`: it can answer the coordinator's dialog.
- After an hour of failed retries, stop and report the blocker locally with the retained report path or question.
- If the coordinator re-announces its address, use that address for subsequent questions and reports.

## Goal
Remote slice 4: from this machine's window, read a far machine's pull request details and images, Approve one so that the approval is recorded on that far machine only (and the card says so), and Send back. The approval format changed today (one v1 record written only by the local window), so this slice starts by settling, with the owner, how a far Approve may be recorded at all. Nothing that writes an approval is built before his answer.


## Read first
- `AGENTS.md`; `tickets/docket-4bo.12.md` in this worktree; `docs/specs/remote.md` R4 and R11 in full (the `act` envelope, `approve_pull` / `send_back` / `retry_send_back` rows, and the paragraph after the table, which still describes the old two writers: a confirm question for `repos`, a window approval for `watch`).
- `docs/specs/pull-approval.md` in full, especially "Far pulls stay read-only until remote R11 ships the action ... The far side rechecks the open pull and action eligibility, writes ... there once and notifies there. The merge guard runs there too. Never copy approvals between machines", and "Contract for the guards".
- What merged today (docket-of9): `crates/docket-core/src/pull/receipt.rs` and `receipt/store.rs` (the v1 record: version, pull, head, by, source, at; verdicts including NotOwner and NotWindow), `crates/docket-window/src/pulls/approval.rs` and `decision.rs` (the only writer), `crates/docket-cli/src/pull.rs` (five-key verdict), `builds/docket-of9/report.md` in the main checkout `/home/rpmessner/dev/utils/docket` ("Authorization paths": no CLI approval command exists; "Far read-only `crates/docket-cli/src/remote.rs` still uses legacy history").
- The remote slices already merged: `crates/docket-cli/src/remote.rs`, `crates/docket-core/src/` remote and `act` code, the far read views in the window, and their tests and fixtures (docket-4bo.6, .9, .10, .11, .13 reports under `builds/` in the main checkout).
- Skills: `tight-spec`, `security-audit` (threat-model the new write path), `tdd`, `design-pack` for the card.


## Tickets
docket-4bo.12. Start with `docket update <id> --status in_progress` for each unclaimed ticket in /home/rpmessner/dev/utils/docket.
The coordinator creates new tickets in the main checkout and closes them after verification. Report discovered work rather than creating tickets here.

## Skills
- Round 1 (now), no approval writer: (a) fix the far read path so it reports approval state from the far machine's v1 verdict instead of legacy question history, with tests against controlled fixtures; (b) far pull details and images, read-only; (c) the decision below, written up; (d) a design page for the far pull request card.
- Round 2 (after the owner's answers): the far Approve and Send back actions through `act` with receipts, operations tested against controlled fixtures, rendered input tests.

- `verify-before-claiming` before writing the report.
- `code-review` on your diff against 7e7fbd33e84bcff310ca1537250123953204649d: Standards then Spec (the tickets above), plus Risk for persistence, wire formats, public APIs, shared config or concurrency. Run axes in this session, without subagents. Fix Critical and Important findings, then re-run the gate.

## Decisions already made
- Approvals are never copied between machines. The merge guard runs on the machine where the merge happens and reads that machine's docket.
- Agents never write an approval. Today the only writer is the local window; a far Approve needs a second way for a record to come into being on the far machine, and that is the owner's decision, not yours. Work out the options and bring them as one plain question: `[docket-4bo.12 question] <question> | options: ... | recommend: ... | why:`. At least cover: what on the far machine writes the record (its docket handling an `act` request that carries the owner role as an assertion); what the record says about where the click happened (a new `source` value such as a named remote window versus pretending to be the local window: never the latter); what the far guards must then accept (the guard contract currently allows only reason `owner_approved`; any change there is a coordinated release with dotfiles and skills); what an agent on either machine would need to forge it and why it cannot, compared with today; what happens offline or when the far head moved.
- The card and receipt must say which machine holds the approval ("Approve on work_mac", "Approved on work_mac"), per `remote.md` R4. Visible change: render before/after of the far pull request card and its receipt at 658 and 1198 (offscreen, made-up data, no real machine names other than `work_mac`), write `/home/rpmessner/dev/utils/docket/builds/docket-4bo.12/design.html` with images in `design/`, send `[docket-4bo.12 design] <path>` and wait.
- Update `docs/specs/remote.md` so its paragraph about the two old writers matches the single record, once the owner has answered.
- No contact with any real far machine: controlled fixtures only. Never write a real approval record anywhere.


## Scope and boundaries
- Allowed: remote read and `act` code in `crates/docket-core` and `crates/docket-cli`, the far pull views in `crates/docket-window/src/`, tests and fixtures, the two specs.
- Not allowed without the owner's answer: any code path that creates a v1 record other than the existing local window writer; any change to the guard contract.
- Other builds are nearby: docket-jei (whole window look), docket-kln and docket-h46 (viewer), docket-yye (menus). Keep edits to shared window files small and list overlaps.
- Protected, do not change: lint tables, `guard/`, `scripts/`, `.github/`, `clippy.toml`, `deny.toml`, `rustfmt.toml`, `crates/docket-platform/tests/boundary.rs`, Cargo files. Functions stay under 100 lines.
- This is the owner's working desktop and other builds are running. Heavy commands one at a time, `nice -n 19` and `CARGO_BUILD_JOBS=4`; focused tests while working, the full gate once at the end. No ticket label on scratch terminals. Never drive, capture or close the owner's own window. Refer to the owner's other machine only as `work_mac`; no host names, account names or paths from it anywhere.
- Do not create, copy or edit ticket files other than through `docket` on your own ticket. No push, no pull request, no ticket close.


## Browser checks
Confirm every image path in `design.html` resolves. No preview service.

For a registered app, use `devserve`. It finds the app folder from anywhere in the worktree. If it lists several apps, choose the one under test. For user-facing work, start from this worktree with `DEVSERVE_OWNER=try-it-docket-4bo.12 devserve up`; otherwise use the launch owner docket-farpulls. Confirm `devserve ls --json` shows this worktree and owner; report unit, URL, database and browser evidence. Report startup or ownership failure rather than improvising a server. For user-facing work, use `walkthrough` to write `builds/docket-4bo.12/walkthrough.json`, seed this preview and run `walkthrough record` against it. Leave the preview running for coordinator close-out; screenshots remain required.
For an unregistered app, use separate ports and a database unique to this worktree. Registration needs operator approval.

## Build loop
Send material blockers to the coordinator with `hc send`. Work until every done criterion holds. Hand off early only near the context limit (above about 85%), at a clean, green point, with a precise list of what remains; a table without its executor is not a stopping point. A partial report must say partial.

## Design
None: nothing a user sees changes.


## Done when
- Round 1: the far read path reports the v1 verdict with tests; the question and the design page have been sent; the gate exits 0 with no approval writer added.

## Report back
At the standing-rules report path: what changed, evidence, review findings per axis (fixed and open), remaining work, commit SHA(s) if any, and final gate output. Include a `## Try it` block for user-facing work: preview unit, owner and URL; walkthrough JSON path; seed commands with preview database settings; recording command, result and video path. Then send the report path as specified above.
