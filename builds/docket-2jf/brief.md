# Brief: docket-2jf

## Standing rules
- You are a build session. Your coordinator is the Claude Code session in Herdr terminal t1fx. Read `hc --skill` before driving terminals.
- Work only in /home/rpmessner/dev/utils/docket-designdispatch on feat/docket-2jf-design-dispatch. One writer per worktree. Start no child agents unless this brief explicitly authorizes them.
- Run one heavy command at a time (full suites, compiles, bundlers) under `nice -n 19`. Cap parallel jobs at about a quarter of the machine’s cores using the stack’s settings (e.g. `CARGO_BUILD_JOBS`, `RUST_TEST_THREADS`, `mix test --max-cases`, `-j`). Run focused tests while working, then the full gate once at the end.
- Never push, open a PR or merge. Commit policy: granular commits authorized here. The coordinator owns publication.
- Use only the ticket repo's offline ticket and document commands: `docket`, run in the main checkout /home/rpmessner/dev/utils/docket (see the `tickets` skill's Ticket tool rule). Never run a tracker's service verbs or start its units. Never run `docket question`, `docket hold`, `docket release` or `docket go` on the real repo from a build. Use a scratch repo for probes.
- Never run `hc` with `XDG_RUNTIME_DIR` changed.
- Start every terminal with `hc run --label ticket=docket-2jf --label scratch=1` so retire can find it in any space.
- Never stop or restart herdr-core or quit Herdr. Never interrupt or kill a terminal you did not start. Terminal removal belongs to the coordinator: stop your own test sessions with `hc kill`, one plain command per line, and list their addresses in the report. Send only to your coordinator or your own authorized children.
- If a guard refuses a command, read the refusal. If it states the accepted form, use that form; otherwise do not route around it in any form, and report the exact command and refusal. Run `git commit` as its own command with `git -C <literal path>`, never chained after `cd` or other commands.
- A question for Ryan goes to the coordinator: `hc send t1fx "[docket-2jf question] <question, options and recommendation>"`. Then wait for the answer in your own terminal; do not guess on anything that changes what gets built. Silence is not an answer.
- If work would change what a user sees beyond the Design section, stop. Send the coordinator a question describing what would change. Do not build it.
- Write your report to /home/rpmessner/dev/utils/docket/builds/docket-2jf/report.md, not inside this worktree. Then run `hc send t1fx "[docket-2jf report] /home/rpmessner/dev/utils/docket/builds/docket-2jf/report.md"`.
- If a report or question send is refused or fails, stay in this turn. Retry the same plain `hc send` every 3 minutes until delivered or 20 retries (one hour). Check `hc read` first if delivery is uncertain. Never use `--force`: it can answer the coordinator's dialog.
- After an hour of failed retries, stop and report the blocker locally with the retained report path or question.
- If the coordinator re-announces its address, use that address for subsequent questions and reports.

## Goal
Design approval slice 3: a ticket marked `design` that has no current owner pick of a pictured proposal is not dispatched. `docket ready` and `ready --go --json` report it as `"pickup":"needs_design"` with a reason, it is left out of the next-to-launch choice and of ready wakes, counted under `capacity.excluded.needs_design`, and Work approvals shows `Needs design approval` with the reason.


## Read first
- `AGENTS.md`; `tickets/docket-2jf.md` in this worktree; `docs/specs/design-approval.md` in full: the dispatch table (every row, including the reasons `missing`, `incomplete`, `pending` and the rest of that list around line 120 to 131), the last-slot example, and Build slices item 3.
- What exists: `crates/docket-core/src/question/design.rs` (proposals, `design_approved`, `approved_option`, supersedes), pickup and ready in `crates/docket-core/src/` (`rg -n 'pickup|Pickup' crates/docket-core/src | head -40`), capacity (`rg -n 'excluded' crates/docket-core/src crates/docket-cli/src | head`), ready wakes in `crates/docket-window/src/wake.rs`, Work approvals cards in `crates/docket-window/src/go/`.
- Pull request 179 (docket-kln, open) is the card the owner uses to pick; this slice reads the same verdict and must agree with it from any worktree.
- Skills: `tdd`, `verify-before-claiming`.


## Tickets
docket-2jf. Start with `docket update <id> --status in_progress` for each unclaimed ticket in /home/rpmessner/dev/utils/docket.
The coordinator creates new tickets in the main checkout and closes them after verification. Report discovered work rather than creating tickets here.

## Skills
- Core first: one pure function from (ticket, its design questions) to the dispatch verdict, table-tested with one test per spec row. Then CLI JSON (`ready`, `ready --go --json`, `capacity --json`), compared exactly, in scratch repos with a temporary HOME. Then the last-slot example, exclusion counts and wake suppression in a scratch repo. Verify the verdict from a linked worktree as the spec requires.
- State changes follow the existing table style; no new lifecycle states outside the spec.

- `verify-before-claiming` before writing the report.
- `code-review` on your diff against e31e288efb813ae640f9b585056655d7ca52ac25: Standards then Spec (the tickets above), plus Risk for persistence, wire formats, public APIs, shared config or concurrency. Run axes in this session, without subagents. Fix Critical and Important findings, then re-run the gate.

## Decisions already made
- The spec is the contract; where it is silent or contradicts existing pickup values, stop and send `[docket-2jf question] ...` with options and a recommendation.
- Unmarked tickets behave exactly as today, byte for byte in JSON apart from fields the spec adds.
- Existing design-marked tickets in this repo that were approved through older plain choice questions have no machine approval. Report (do not decide) what each open `design` ticket in the main checkout would show under the new rule, read-only: `docket ready --go --json` there. The coordinator needs that list before this merges, because builds in progress must not be stranded.
- The Work approvals label is the one visible change. Build everything else first. For the label: render before/after of a Work approvals card at 658 and 1198 (offscreen, made-up data, enough text to wrap) showing `Needs design approval` and its reason in two treatments, write `/home/rpmessner/dev/utils/docket/builds/docket-2jf/design.html` with images in `design/`, send `[docket-2jf design] <path>`, and do not commit the label until the relay.
- The dispatch and launcher scripts in the skills repo read `pickup`; list the exact JSON they will now see so the coordinator can route it (read-only there).


## Scope and boundaries
- Allowed: pickup, ready, capacity and wake code in `crates/docket-core`, `crates/docket-cli`, the minimal `crates/docket-window` wake and Work approvals changes, help text, catalog, skill text, tests.
- Other builds are active in `docket-window` (docket-jei look, docket-yye menus, docket-h46 viewer, docket-4bo.12 remote, docket-1cb pull card) and in `docket-cli` (docket-yvy ticket writes). Keep edits local and list overlaps. Merge `origin/feat/docket-dnc.37.3-split-desk` before the final gate.
- Protected, do not change: lint tables, `guard/`, `scripts/`, `.github/`, `clippy.toml`, `deny.toml`, `rustfmt.toml`, `crates/docket-platform/tests/boundary.rs`, Cargo files. Functions stay under 100 lines.
- This is the owner's working desktop and other builds are running. Heavy commands one at a time, `nice -n 19` and `CARGO_BUILD_JOBS=4`; focused tests while working, the full gate once at the end. No ticket label on scratch terminals. Never drive, capture or close the owner's own window.
- Do not create, copy or edit ticket files other than through `docket` on your own ticket. No push, no pull request, no ticket close.


## Browser checks
Confirm every image path in `design.html` resolves. No preview service.

For a registered app, use `devserve`. It finds the app folder from anywhere in the worktree. If it lists several apps, choose the one under test. For user-facing work, start from this worktree with `DEVSERVE_OWNER=try-it-docket-2jf devserve up`; otherwise use the launch owner docket-designdispatch. Confirm `devserve ls --json` shows this worktree and owner; report unit, URL, database and browser evidence. Report startup or ownership failure rather than improvising a server. For user-facing work, use `walkthrough` to write `builds/docket-2jf/walkthrough.json`, seed this preview and run `walkthrough record` against it. Leave the preview running for coordinator close-out; screenshots remain required.
For an unregistered app, use separate ports and a database unique to this worktree. Registration needs operator approval.

## Build loop
Send material blockers to the coordinator with `hc send`. Work until every done criterion holds. Hand off early only near the context limit (above about 85%), at a clean, green point, with a precise list of what remains; a table without its executor is not a stopping point. A partial report must say partial.

## Design
None: nothing a user sees changes.


## Done when
- Every dispatch table row is a named passing test; the CLI JSON matches the spec; the last-slot example passes in a scratch repo.
- The design page for the label has been sent and the label is uncommitted pending the answer.
- `nice -n 19 env CARGO_BUILD_JOBS=4 RUST_TEST_THREADS=4 scripts/gate.sh` exits 0.

## Report back
At the standing-rules report path: what changed, evidence, review findings per axis (fixed and open), remaining work, commit SHA(s) if any, and final gate output. Include a `## Try it` block for user-facing work: preview unit, owner and URL; walkthrough JSON path; seed commands with preview database settings; recording command, result and video path. Then send the report path as specified above.
