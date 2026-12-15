# Brief: docket-n63

## Standing rules
- You are a build session. Your coordinator is the Claude Code session in Herdr terminal t1fx. Read `hc --skill` before driving terminals.
- Work only in /home/rpmessner/dev/utils/docket-designproposal on feat/docket-n63-design-proposal. One writer per worktree. Start no child agents unless this brief explicitly authorizes them.
- Run one heavy command at a time (full suites, compiles, bundlers) under `nice -n 19`. Cap parallel jobs at about a quarter of the machine’s cores using the stack’s settings (e.g. `CARGO_BUILD_JOBS`, `RUST_TEST_THREADS`, `mix test --max-cases`, `-j`). Run focused tests while working, then the full gate once at the end.
- Never push, open a PR or merge. Commit policy: granular commits authorized here. The coordinator owns publication.
- Use only the ticket repo's offline ticket and document commands: `docket`, run in the main checkout /home/rpmessner/dev/utils/docket (see the `tickets` skill's Ticket tool rule). Never run a tracker's service verbs or start its units. Never run `docket question`, `docket hold`, `docket release` or `docket go` on the real repo from a build. Use a scratch repo for probes.
- Never run `hc` with `XDG_RUNTIME_DIR` changed.
- Start every terminal with `hc run --label ticket=docket-n63 --label scratch=1` so retire can find it in any space.
- Never stop or restart herdr-core or quit Herdr. Never interrupt or kill a terminal you did not start. Terminal removal belongs to the coordinator: stop your own test sessions with `hc kill`, one plain command per line, and list their addresses in the report. Send only to your coordinator or your own authorized children.
- If a guard refuses a command, read the refusal. If it states the accepted form, use that form; otherwise do not route around it in any form, and report the exact command and refusal. Run `git commit` as its own command with `git -C <literal path>`, never chained after `cd` or other commands.
- A question for Ryan goes to the coordinator: `hc send t1fx "[docket-n63 question] <question, options and recommendation>"`. Then wait for the answer in your own terminal; do not guess on anything that changes what gets built. Silence is not an answer.
- Write your report to /home/rpmessner/dev/utils/docket/builds/docket-n63/report.md, not inside this worktree. Then run `hc send t1fx "[docket-n63 report] /home/rpmessner/dev/utils/docket/builds/docket-n63/report.md"`.
- If a report or question send is refused or fails, stay in this turn. Retry the same plain `hc send` every 3 minutes until delivered or 20 retries (one hour). Check `hc read` first if delivery is uncertain. Never use `--force`: it can answer the coordinator's dialog.
- After an hour of failed retries, stop and report the blocker locally with the retained report path or question.
- If the coordinator re-announces its address, use that address for subsequent questions and reports.

## Goal
Slice 1 of design approval: docket can create, list, show and replay a design proposal, and report whether it is approved. A design proposal is a ticket question of kind `design` whose options each carry named changes with their images. No window change in this slice.


## Read first
- `AGENTS.md`; `tickets/docket-n63.md` in this worktree; `docs/specs/design-approval.md` in full (sections "Proposal and answer", "Contract for the launcher", and slice 1 under "Build slices"). The spec is the authority; the owner's decisions are cited in it by question id.
- `crates/docket-core/src/question.rs` (the machine), `question/record.rs` (`event`, `create`, `apply`, `validate`, `decode`, `approves`), `question/store.rs`, `crates/docket-cli/src/question.rs` and `question/{answer,ls,reopen}.rs`, the question state table in `crates/docket-fsm`.
- `.claude/skills/verify-merge/SKILL.md`: the merge-approval check reads question files. Your change must not alter what `approves` returns for any existing file.


## Tickets
docket-n63. Start with `docket update <id> --status in_progress` for each unclaimed ticket in /home/rpmessner/dev/utils/docket.
The coordinator creates new tickets in the main checkout and closes them after verification. Report discovered work rather than creating tickets here.

## Skills
- `tdd` at the core seam (bytes of a question file in, a design verdict out) and at the CLI (`question new --kind design ...`, `question show --json`, `question ls --json`) against a scratch clone with a temporary HOME.
- The design verdict is a decision table (spec: which answers count). Declare it as data with a named reason per refusal; reuse the question machine in `docket-fsm`, and add transitions only if the spec requires one (superseding, reopen clearing the approval).
- `security-audit` mindset in review: an agent must never be able to produce `design_approved: true`.

- `verify-before-claiming` before writing the report.
- `code-review` on your diff against 25796ccbf41430efa1c2eb5e096614ccf742cb31: Standards then Spec (the tickets above), plus Risk for persistence, wire formats, public APIs, shared config or concurrency. Run axes in this session, without subagents. Fix Critical and Important findings, then re-run the gate.

## Decisions already made
- All in the spec. In particular: kind `design` on a ticket only, never with a pull request; `options` strings are the keys; `design_options` maps each option to change names to ordered image URLs; an empty map means "no design" and can never be approved; a pick by the owner of one pictured option is the approval; text answers, multi-picks, generic choice and confirm never pass; the proposal fingerprint is SHA-256 over the canonical JSON of the fields the spec lists, bound at answer time; a changed proposal is a new question that names the old one in `supersedes`; only the tail of that chain counts.
- Image URL rule: same repository, `https://github.com/OWNER/REPO/blob/<40 lowercase hex>/TICKET/NAME/FILE.png?raw=true`, safe relative path. Validate the shape only; this slice fetches nothing.
- `question show --json` gains the derived fields `design_approved`, `proposal`, `approved_option` for design questions only; ordinary question JSON is unchanged byte for byte.
- Old question files still read, and strict readers are upgraded before new writes are enabled: say in the report how an older installed docket behaves when it meets a design question file.
- This slice does not change dispatch, the window, or any merge path. The window may show a design question as it shows any choice question today; do not style it.
- Owner answers come from the window in real use. The CLI's owner flag exists for tests in scratch stores; never use it against the real store.


## Scope and boundaries
- Allowed: `crates/docket-core/src/question*`, `crates/docket-fsm` if a transition is needed, `crates/docket-cli/src/question*`, tests, `docs/specs/design-approval.md` and `docs/specs/docket.md` where they must state what was built, `--skill` text for the new kind.
- Protected, do not change: lint tables, `guard/`, `scripts/`, `.github/`, `clippy.toml`, `deny.toml`, `rustfmt.toml`, `crates/docket-platform/tests/boundary.rs`, Cargo files. If the fingerprint needs a dependency that is not already in `Cargo.lock` (check `sha2` and a canonical JSON writer first; a small in-crate canonical writer for this fixed shape is acceptable), stop and send the exact lines to the coordinator.
- Functions stay under the lint limit of 100 lines. `crates/docket-cli/src/args/tests.rs` holds a table of every command path and `crates/docket-cli/tests/fixtures/help.txt` the default help: a new or changed command must be added to both.
- This is the owner's working desktop and other builds are running. Heavy commands one at a time, `nice -n 19` and `CARGO_BUILD_JOBS=4`; focused tests while working, the full gate once at the end. No ticket label on scratch terminals. Never drive, capture or close the owner's own window.
- Do not create, copy or edit ticket files other than through `docket` on your own ticket. No push, no pull request, no ticket close: the coordinator does those.
- Merge `origin/feat/docket-dnc.37.3-split-desk` before your final gate.


## Browser checks
None.

For a registered app, use `devserve`. It finds the app folder from anywhere in the worktree. If it lists several apps, choose the one under test. For user-facing work, start from this worktree with `DEVSERVE_OWNER=try-it-docket-n63 devserve up`; otherwise use the launch owner docket-designproposal. Confirm `devserve ls --json` shows this worktree and owner; report unit, URL, database and browser evidence. Report startup or ownership failure rather than improvising a server. For user-facing work, use `walkthrough` to write `builds/docket-n63/walkthrough.json`, seed this preview and run `walkthrough record` against it. Leave the preview running for coordinator close-out; screenshots remain required.
For an unregistered app, use separate ports and a database unique to this worktree. Registration needs operator approval.

## Build loop
Send material blockers to the coordinator with `hc send`. Work until every done criterion holds. Hand off early only near the context limit (above about 85%), at a clean, green point, with a precise list of what remains; a table without its executor is not a stopping point. A partial report must say partial.

## Done when
- A design proposal round-trips through creation, list, show and replay in a scratch clone; invalid evidence, ambiguous mappings and agent answers fail, each a named test.
- Pick, reopen, pick "Neither", supersede: the derived verdict is right after each step, read from a second linked worktree.
- Every existing question file fixture still round-trips byte for byte, and `python3 .agents/skills/verify-merge/verify-merge.py "$HOME/dev/dotfiles/agents/claude-hooks" "$HOME/dev/utils/skills/pi/house-guard/index.ts"` still reports 0 discrepancies.
- `nice -n 19 env CARGO_BUILD_JOBS=4 RUST_TEST_THREADS=4 scripts/gate.sh` exits 0.

## Report back
At the standing-rules report path: what changed, evidence, review findings per axis (fixed and open), remaining work, commit SHA(s) if any, and final gate output. Include a `## Try it` block for user-facing work: preview unit, owner and URL; walkthrough JSON path; seed commands with preview database settings; recording command, result and video path. Then send the report path as specified above.
