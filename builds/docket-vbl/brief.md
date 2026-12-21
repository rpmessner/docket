# Brief: docket-vbl

## Standing rules
- You are a build session. Your coordinator is the Claude Code session in Herdr terminal t1fx. Read `hc --skill` before driving terminals.
- Work only in ~/dev/utils/docket-vblround on design/docket-vbl-signed-approve. One writer per worktree. Start no child agents unless this brief explicitly authorizes them. Authorized without asking: the fresh test sessions this brief requires, as read-only interactive pi (`hc run --bg`, `--tools read --no-mcp --no-skills --no-context-files --no-session`) labelled `scratch=1` and `ticket=docket-vbl`, at most five at a time. No other child sessions.
- Run one heavy command at a time (full suites, compiles, bundlers) under `nice -n 19`. Cap parallel jobs at about a quarter of the machine’s cores using the stack’s settings (e.g. `CARGO_BUILD_JOBS`, `RUST_TEST_THREADS`, `mix test --max-cases`, `-j`). Run focused tests while working, then only the gates named under Done when for paths you touched. Builds never run the Python 3.9 check. Publish runs every gate.
- Never push, open a PR or merge. Commit policy: granular commits authorized here. The coordinator owns publication.
- Use only the ticket repo's offline ticket and document commands: `docket`, run in the main checkout ~/dev/utils/docket (see the `tickets` skill's Ticket tool rule). Never run a tracker's service verbs or start its units. Never run `docket question`, `docket hold`, `docket release` or `docket go` on the real repo from a build. Use a scratch repo for probes.
- Never run `hc` with `XDG_RUNTIME_DIR` changed.
- Start every terminal with `hc run --label ticket=docket-vbl --label scratch=1` so retire can find it in any space.
- Never stop or restart herdr-core or quit Herdr. Never interrupt or kill a terminal you did not start. Terminal removal belongs to the coordinator: stop your own test sessions with `hc kill`, one plain command per line, and list their addresses in the report. Send only to your coordinator or your own authorized children.
- If a guard refuses a command, read the refusal. If it states the accepted form, use that form; otherwise do not route around it in any form, and report the exact command and refusal. Run `git commit` as its own command with `git -C <literal path>`, never chained after `cd` or other commands.
- A question for Ryan goes to the coordinator: `hc send t1fx "[docket-vbl question] <question, options and recommendation>"`. Then wait for the answer in your own terminal; do not guess on anything that changes what gets built. Silence is not an answer.
- For `Design round: mockups only`, produce only `design-pack` views under ~/dev/utils/docket/builds/docket-vbl/ and throwaway prototype commits on this branch. Leave separate PNGs for every option in this worktree’s `.pi/design/TICKET/NAME/FILE.png`. Run `hc send t1fx "[docket-vbl images] <folder and proposed option/change names>"` for the coordinator to publish images only. Wait for the `pr-assets` commit. Report the folder, option → change mapping and each pinned URL on its own `Image: https://github.com/OWNER/REPO/blob/FULL_COMMIT/TICKET/NAME/FILE.png?raw=true` line in evidence order. No product build or Try it.
- If work would change what a user sees beyond the Design section, stop. Send the coordinator a question describing what would change. The coordinator marks the ticket and re-asks. Do not build it or change labels to bypass review.
- Write your report to ~/dev/utils/docket/builds/docket-vbl/report.md, not inside this worktree. Then run `hc send t1fx "[docket-vbl report] ~/dev/utils/docket/builds/docket-vbl/report.md"`.
- If a report or question send is refused or fails, stay in this turn. Retry the same plain `hc send` every 3 minutes until delivered or 20 retries (one hour). Check `hc read` first if delivery is uncertain. Never use `--force`: it can answer the coordinator's dialog.
- After an hour of failed retries, stop and report the blocker locally with the retained report path or question.
- If the coordinator re-announces its address, use that address for subsequent questions and reports.

## Goal
Spec and design round for docket-vbl (option B): approving a far machine's pull request from this desktop with a signed click. Deliver the spec with its threat list and mockups of the far pull request card for the owner to pick from. No production code.


## Read first
- `AGENTS.md`; `docket show docket-vbl` in the main checkout `~/dev/utils/docket` (all sections and Notes).
- `docs/specs/design-approval.md`, the pull approval contract and decisions 18–21 in `docs/specs/docket.md`; the `verify-merge` skill in this repo (`.claude/skills/verify-merge`) for how approval is checked today.
- The far protocol: `crates/docket-window/src/machines/` and the reviewed far `act` operations (docket-4bo.12 and docket-4bo.15 reports in `builds/`), and today's far pull request card after docket-21m (merged).
- The merge guards that read approvals: `~/dev/dotfiles/agents/claude-hooks/merge-approval.py`, `~/.agents/skills/dispatch/scripts/closeout.py` (`require_approval` area). Read only.


## Tickets
docket-vbl. The coordinator has claimed the tickets. Do not change ticket status.
The coordinator creates new tickets in the main checkout and closes them after verification. Report discovered work rather than creating tickets here.

## Skills
- `tight-spec` for the spec (save it under `docs/specs/` per the tickets skill), `security-audit` for the threat list, `design-pack` and `ux-critique` for the card.
- Mockups are real whole-window `Request::Shot` captures with made-up projects (far tab on work_mac, open pull request card): pairing not set up, paired and approvable, busy, refused (stale version, expired, unpaired), receipt after approval. 658 and 1198 where layout differs. Use the shared busy button (docket-4kb.13).

- `verify-before-claiming` before writing the report.
- `code-review` on your diff against 8231333585d7a0eda8b82ee639f8e8f96e7611d2: Standards then Spec (the tickets above), plus Risk for persistence, wire formats, public APIs, shared config or concurrency. Run axes in this session, without subagents. Fix Critical and Important findings, then re-run the gate.

## Decisions already made
- Option B, owner's pick (docket-q-1b583f2a2b3d15ba). Option A (unsigned message) is out. No copying of approvals between machines; the far machine writes its own record after verifying.
- The threat list must cover agents on either machine: reading the pairing key, replaying, altering, forging, approving a changed head, unpairing races; say honestly what remains.
- Changes to the record or verdict that dotfiles and skills guards read must be named, with the coordinated release order.


## Scope and boundaries
- Branch `design/docket-vbl-signed-approve` in worktree `~/dev/utils/docket-vblround`, from the integration tip. Commit the spec and mockup code there; never push or open a pull request.
- Leave dotfiles and skills alone. Other builds: docket-tn7 (chat buttons on far cards; it edits machines/view/pull_cards.rs too), docket-lqi.11, docket-lqi.14.
- Questions as `[docket-vbl question] ...` with `hc send t1fx`. Owner decisions you need go to me as one numbered round with a recommendation each. If a guard blocks a command, ask me.


## Browser checks
None.

For a registered app, use `devserve`. It finds the app folder from anywhere in the worktree. If it lists several apps, choose the one under test. For user-facing work, start from this worktree with `DEVSERVE_OWNER=try-it-docket-vbl devserve up`; otherwise use the launch owner docket-vblround. Confirm `devserve ls --json` shows this worktree and owner; report unit, URL, database and browser evidence. Report startup or ownership failure rather than improvising a server. For user-facing work, use `walkthrough` to write `builds/docket-vbl/walkthrough.json`, seed this preview and run `walkthrough record` against it. Leave the preview running for coordinator close-out; screenshots remain required.
For an unregistered app, use separate ports and a database unique to this worktree. Registration needs operator approval.

## Build loop
Send material blockers to the coordinator with `hc send`. Work until every done criterion holds. Hand off early only near the context limit (above about 85%), at a clean, green point, with a precise list of what remains; a table without its executor is not a stopping point. A partial report must say partial.

## Design
Design round: mockups only


## Done when
- The spec with threat list is committed on the branch; `builds/docket-vbl/report.md` summarises it, lists the owner decisions needed, and lists each card option with its captures (PNG paths in the evidence folder, named `<change>/<option>.png` with `<change>/today.png` as before), ux-critique notes and a recommendation.
- Report sent as `[docket-vbl report] PATH`.

## Report back
Write one file at the standing-rules report path:
- Coordinator marked this brief `Small` under Done when: use the `pr` skill’s format only (Summary, Evidence, Merge Danger), then append `## Review notes` with findings per axis and anything unverified. The coordinator creates `pr.md`.
- Otherwise: what changed, evidence, review findings per axis (fixed and open), remaining work, commit SHA(s) if any, and final gate output.

For either format, include a `## Try it` block for user-facing work: preview unit, owner and URL; walkthrough JSON path; seed commands with preview database settings; recording command, result and video path. Then send the report path as specified above.
