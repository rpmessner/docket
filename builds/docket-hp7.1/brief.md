# Brief: docket-hp7.1

## Standing rules
- You are a build session. Your coordinator is the Claude Code session in Herdr terminal t1fx. Read `hc --skill` before driving terminals.
- Work only in ~/dev/utils/docket-boardcall on feat/docket-hp7.1-board-call. One writer per worktree. Start no child agents unless this brief explicitly authorizes them. Authorized without asking: the fresh test sessions this brief requires, as read-only interactive pi (`hc run --bg`, `--tools read --no-mcp --no-skills --no-context-files --no-session`) labelled `scratch=1` and `ticket=docket-hp7.1`, at most five at a time. No other child sessions.
- Run one heavy command at a time (full suites, compiles, bundlers) under `nice -n 19`. Cap parallel jobs at about a quarter of the machine’s cores using the stack’s settings (e.g. `CARGO_BUILD_JOBS`, `RUST_TEST_THREADS`, `mix test --max-cases`, `-j`). Run focused tests while working, then the full gate once at the end.
- Never push, open a PR or merge. Commit policy: granular commits authorized here. The coordinator owns publication.
- Use only the ticket repo's offline ticket and document commands: `docket`, run in the main checkout ~/dev/utils/docket (see the `tickets` skill's Ticket tool rule). Never run a tracker's service verbs or start its units. Never run `docket question`, `docket hold`, `docket release` or `docket go` on the real repo from a build. Use a scratch repo for probes.
- Never run `hc` with `XDG_RUNTIME_DIR` changed.
- Start every terminal with `hc run --label ticket=docket-hp7.1 --label scratch=1` so retire can find it in any space.
- Never stop or restart herdr-core or quit Herdr. Never interrupt or kill a terminal you did not start. Terminal removal belongs to the coordinator: stop your own test sessions with `hc kill`, one plain command per line, and list their addresses in the report. Send only to your coordinator or your own authorized children.
- If a guard refuses a command, read the refusal. If it states the accepted form, use that form; otherwise do not route around it in any form, and report the exact command and refusal. Run `git commit` as its own command with `git -C <literal path>`, never chained after `cd` or other commands.
- A question for Ryan goes to the coordinator: `hc send t1fx "[docket-hp7.1 question] <question, options and recommendation>"`. Then wait for the answer in your own terminal; do not guess on anything that changes what gets built. Silence is not an answer.
- For `Design round: mockups only`, produce only `design-pack` views under ~/dev/utils/docket/builds/docket-hp7.1/ and throwaway prototype commits on this branch. Leave separate PNGs for every option in this worktree’s `.pi/design/TICKET/NAME/FILE.png`. Run `hc send t1fx "[docket-hp7.1 images] <folder and proposed option/change names>"` for the coordinator to publish images only. Wait for the `pr-assets` commit. Report the folder, option → change mapping and each pinned URL on its own `Image: https://github.com/OWNER/REPO/blob/FULL_COMMIT/TICKET/NAME/FILE.png?raw=true` line in evidence order. No product build or Try it.
- If work would change what a user sees beyond the Design section, stop. Send the coordinator a question describing what would change. The coordinator marks the ticket and re-asks. Do not build it or change labels to bypass review.
- Write your report to ~/dev/utils/docket/builds/docket-hp7.1/report.md, not inside this worktree. Then run `hc send t1fx "[docket-hp7.1 report] ~/dev/utils/docket/builds/docket-hp7.1/report.md"`.
- If a report or question send is refused or fails, stay in this turn. Retry the same plain `hc send` every 3 minutes until delivered or 20 retries (one hour). Check `hc read` first if delivery is uncertain. Never use `--force`: it can answer the coordinator's dialog.
- After an hour of failed retries, stop and report the blocker locally with the retained report path or question.
- If the coordinator re-announces its address, use that address for subsequent questions and reports.

## Goal
Build docket-hp7.1: one read-only docket call that returns the whole board state coordinators need, so the scripts stop re-deriving docket's rules. Today `go-state.py` (dispatch skill) spawns docket at least seven times and computes stale holds, finished epics, approved work outside the queue and unreported builds itself; two of those rules have drifted from docket-core.


## Read first
- `AGENTS.md`; the ticket and its epic (`docket show docket-hp7.1`, `docket show docket-hp7` in the main checkout `~/dev/utils/docket`).
- `~/.agents/skills/dispatch/scripts/go-state.py` in full (read only; it is another repository): every key it prints and how each is computed. Then `crates/docket-core/src/stalled.rs` (note the constant near line 53 commented as matching dispatch's stale-holds grace period), `Repository::finished_epic` (repository.rs near 403), `pickup`, holds, and the CLI's `stalled` command and its JSON contract tests.
- `codebase-design` and `tdd` skills.


## Tickets
docket-hp7.1. Start with `docket update <id> --status in_progress` for each unclaimed ticket in ~/dev/utils/docket.
The coordinator creates new tickets in the main checkout and closes them after verification. Report discovered work rather than creating tickets here.

## Skills
- First write down, as a table in the report, each go-state key, its Python rule, the docket-core rule if one exists, and whether they agree. Known disagreements: hold staleness (core applies the grace period only to rescope holds; Python to every non-waiting hold) and finished epics (core counts open descendants; Python direct children). Run both on this repository's real tickets (read only) and list any ticket on which they differ.
- If a disagreement changes an answer on real data, stop and send me the cases with your recommendation: which rule stops coordinators is the owner's call. If they agree on real data, take core's rule and say so.
- Add the missing facts to `docket stalled --json` as new keys, without changing or removing existing keys (other tools parse them): stale holds with age and reason, finished epics, approved work outside the queue with why. Unreported builds need live terminals: include them only when Herdr answers, else null with a reason; docket must work without Herdr.
- CLI contract tests for every new key, including Herdr absent. Record timing before and after on this repository (three runs, median) for go-state.py and for the new call.
- Do not edit the skills or dotfiles repositories. End the report with the exact mapping the skills coordinator needs: go-state key to new JSON path.
- `verify-before-claiming` and `code-review` (Standards, Spec, Risk for the JSON contract) before the report.

- `verify-before-claiming` before writing the report.
- `code-review` on your diff against e8a700d4fa678c1c11b7b86f750b441e4fdb7342: Standards then Spec (the tickets above), plus Risk for persistence, wire formats, public APIs, shared config or concurrency. Run axes in this session, without subagents. Fix Critical and Important findings, then re-run the gate.

## Decisions already made
- Scripts that drive git, GitHub, worktrees and terminals stay in the skills. Only record logic moves.
- Existing JSON keys and text output do not change.


## Scope and boundaries
- Allowed: `crates/docket-core/`, `crates/docket-cli/`, their tests, `docs/` for the command's contract.
- Protected, do not change: lint tables, `guard/`, `scripts/`, `.github/`, `clippy.toml`, `deny.toml`, `rustfmt.toml`, `crates/docket-platform/tests/boundary.rs`, Cargo files. If a Cargo line must change, stop and send me the exact line.
- This is the owner's working desktop and several other builds are running. Heavy commands one at a time, `nice -n 19`, `CARGO_BUILD_JOBS=2`, `RUST_TEST_THREADS=2`. No ticket label on scratch terminals. Never drive, capture or close the owner's own window.
- Do not create, copy or edit ticket files. No push, no pull request, no ticket close. Questions to me with `hc send`.


## Browser checks
None.

For a registered app, use `devserve`. It finds the app folder from anywhere in the worktree. If it lists several apps, choose the one under test. For user-facing work, start from this worktree with `DEVSERVE_OWNER=try-it-docket-hp7.1 devserve up`; otherwise use the launch owner docket-boardcall. Confirm `devserve ls --json` shows this worktree and owner; report unit, URL, database and browser evidence. Report startup or ownership failure rather than improvising a server. For user-facing work, use `walkthrough` to write `builds/docket-hp7.1/walkthrough.json`, seed this preview and run `walkthrough record` against it. Leave the preview running for coordinator close-out; screenshots remain required.
For an unregistered app, use separate ports and a database unique to this worktree. Registration needs operator approval.

## Build loop
Send material blockers to the coordinator with `hc send`. Work until every done criterion holds. Hand off early only near the context limit (above about 85%), at a clean, green point, with a precise list of what remains; a table without its executor is not a stopping point. A partial report must say partial.

## Design
None: nothing a user sees changes.


## Done when
- `scripts/gate.sh` exits 0, the worktree is clean and committed, and the report has the rule table, the differences on real data, the timings and the key mapping, sent as `[docket-hp7.1 report] PATH`.

## Report back
At the standing-rules report path: what changed, evidence, review findings per axis (fixed and open), remaining work, commit SHA(s) if any, and final gate output. Include a `## Try it` block for user-facing work: preview unit, owner and URL; walkthrough JSON path; seed commands with preview database settings; recording command, result and video path. Then send the report path as specified above.
