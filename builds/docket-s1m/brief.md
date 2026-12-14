# Brief: docket-s1m

## Standing rules
- You are a build session. Your coordinator is the Claude Code session in Herdr terminal t1fx. Read `hc --skill` before driving terminals.
- Work only in /home/rpmessner/dev/utils/docket-holdask on fix/docket-s1m-hold-points-at-ask. One writer per worktree. Start no child agents unless this brief explicitly authorizes them.
- Never push, open a PR or merge. Commit policy: granular commits authorized here. The coordinator owns publication.
- Use only the ticket repo's offline ticket and document commands: `docket`, run in the main checkout /home/rpmessner/dev/utils/docket (see the `tickets` skill's Ticket tool rule). Never run a tracker's service verbs or start its units. Never run `docket question`, `docket hold`, `docket release` or `docket go` on the real repo from a build. Use a scratch repo for probes.
- Never run `hc` with `XDG_RUNTIME_DIR` changed.
- Start every terminal with `hc run --label ticket=docket-s1m --label scratch=1` so retire can find it in any space.
- Never stop or restart herdr-core or quit Herdr. Never interrupt or kill a terminal you did not start. Terminal removal belongs to the coordinator: stop your own test sessions with `hc kill`, one plain command per line, and list their addresses in the report. Send only to your coordinator or your own authorized children.
- If a guard refuses a command, read the refusal. If it states the accepted form, use that form; otherwise do not route around it in any form, and report the exact command and refusal. Run `git commit` as its own command with `git -C <literal path>`, never chained after `cd` or other commands.
- A question for Ryan goes to the coordinator: `hc send t1fx "[docket-s1m question] <question, options and recommendation>"`. Then wait for the answer in your own terminal; do not guess on anything that changes what gets built. Silence is not an answer.
- Write your report to /home/rpmessner/dev/utils/docket/builds/docket-s1m/report.md, not inside this worktree. Then run `hc send t1fx "[docket-s1m report] /home/rpmessner/dev/utils/docket/builds/docket-s1m/report.md"`.
- If a report or question send is refused or fails, stay in this turn. Retry the same plain `hc send` every 3 minutes until delivered or 20 retries (one hour). Check `hc read` first if delivery is uncertain. Never use `--force`: it can answer the coordinator's dialog.
- After an hour of failed retries, stop and report the blocker locally with the retained report path or question.
- If the coordinator re-announces its address, use that address for subsequent questions and reports.

## Goal
A hold that waits on the owner stops adding a second, cryptic action when the real ask already exists. Owner, 2026-12-14: "what does this waits on the owner's answer action I need to take mean? ... posting actions that are cryptic". Since docket-fow every `docket hold <id> --waits-on owner` shows as a step on Your steps with the hold reason as its instruction; coordinators wrote those reasons as notes to themselves, and often a question or step for the same thing already existed.


## Read first
- `AGENTS.md`; `tickets/docket-s1m.md` in this worktree; `builds/docket-fow/report.md`.
- `crates/docket-core` holds store (`repository/store/holds.rs`), steps, questions, `pickup.rs`, `stalled.rs`; `crates/docket-cli` `hold`, `release`, `step`; the window's Your steps list and Go Approved rows.
- `docs/specs/docket.md` decisions 33, 33a, 39; `docs/coordinator.md`.


## Tickets
docket-s1m. Start with `docket update <id> --status in_progress` for each unclaimed ticket in /home/rpmessner/dev/utils/docket.
The coordinator creates new tickets in the main checkout and closes them after verification. Report discovered work rather than creating tickets here.

## Skills
- `tdd` at the CLI seam in scratch repos; rendered tests at 658 and 1198 for Your steps. `ui-patterns` for the refusal and help wording.

- `verify-before-claiming` before writing the report.
- `code-review` on your diff against b7c4fcc7fb5684e7d854cc3fe94c9cbf4dc190e4: Standards then Spec (the tickets above), plus Risk for persistence, wire formats, public APIs, shared config or concurrency. Run axes in this session, without subagents. Fix Critical and Important findings, then re-run the gate.

## Decisions already made
- `docket hold <id> --waits-on owner` is refused (exit 2) when the ticket already has an open question or an open owner step; the message names that ask and says the ticket is already accounted for.
- A hold may point at an existing ask: `--waits-on <question id>` or `--waits-on <step id>`. It records why the ticket waits, creates no step, reads `waiting_on_you` with the ask's own text, and ends when that ask is answered, done or withdrawn. It must be an open ask in a configured repo.
- A plain owner hold with no existing ask keeps creating the step. Its help says the reason is shown to the owner as an instruction: what to do, what he should see. A reason that reads as a note about waiting (starts with "waits", "waiting", "blocked", "pending") is refused with that explanation.
- No copy option on hold: help says a command to copy needs `step create --copy` and no hold.
- No automatic migration. `docket hold --list --json` marks holds whose ticket also has another open ask so coordinators can release them; list the JSON change in the report for the skills coordinator.
- The precedence table in decision 39 was just changed by docket-cl2 and docket-fow (both merged); add to it, do not reorder it.


## Scope and boundaries
- Allowed: `crates/docket-core/`, `crates/docket-cli/`, `crates/docket-window/` (Your steps and Approved rows only), `docs/specs/docket.md`, `docs/coordinator.md`, `README.md`. Tests use scratch repos and fake Herdr; never the real stores. Do not edit the skills repo.
- A sibling build, docket-8oi, is adding a `waiting_for_slot` pickup in `pickup.rs` and `stalled.rs`; keep to holds.
- Protected, do not change: lint tables, `guard/`, `scripts/`, `clippy.toml`, `deny.toml`, `rustfmt.toml`, `crates/docket-platform/tests/boundary.rs`. Functions stay under the lint's 100 lines.
- This is the owner's working desktop and several builds are running. Heavy commands one at a time, `nice -n 19` and `CARGO_BUILD_JOBS=4`; focused tests while working, the full gate once at the end. No ticket label on scratch terminals. Scratch windows per AGENTS.md. Never drive, capture or close the owner's own window. Captures use made-up data.
- Do not create, copy or edit ticket files other than through `docket` on your own ticket. Merge `origin/feat/docket-dnc.37.3-split-desk` before your final gate; ask me if a sibling's merged change collides.


## Browser checks
None.

For a registered app, use `devserve`. It finds the app folder from anywhere in the worktree. If it lists several apps, choose the one under test. For user-facing work, start from this worktree with `DEVSERVE_OWNER=try-it-docket-s1m devserve up`; otherwise use the launch owner docket-holdask. Confirm `devserve ls --json` shows this worktree and owner; report unit, URL, database and browser evidence. Report startup or ownership failure rather than improvising a server. For user-facing work, use `walkthrough` to write `builds/docket-s1m/walkthrough.json`, seed this preview and run `walkthrough record` against it. Leave the preview running for coordinator close-out; screenshots remain required.
For an unregistered app, use separate ports and a database unique to this worktree. Registration needs operator approval.

## Build loop
Send material blockers to the coordinator with `hc send`. Work until every done criterion holds. Hand off early only near the context limit (above about 85%), at a clean, green point, with a precise list of what remains; a table without its executor is not a stopping point. A partial report must say partial.

## Done when
- Refusal tested with an open question and with an open step; the note-style reason refusal tested.
- Hold on a question id and on a step id: no extra step, `waiting_on_you` with the ask's text, released when the ask closes.
- Rendered before and after captures (made-up data) showing one action where there were two.
- Help, spec and coordinator doc updated; JSON changes listed.
- A `## Try it` block for the owner.
- `nice -n 19 env CARGO_BUILD_JOBS=4 RUST_TEST_THREADS=4 scripts/gate.sh` exits 0.

## Report back
At the standing-rules report path: what changed, evidence, review findings per axis (fixed and open), remaining work, commit SHA(s) if any, and final gate output. Include a `## Try it` block for user-facing work: preview unit, owner and URL; walkthrough JSON path; seed commands with preview database settings; recording command, result and video path. Then send the report path as specified above.
