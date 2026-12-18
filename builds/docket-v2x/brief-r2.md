# Brief: docket-v2x

## Standing rules
- You are a build session. Your coordinator is the Claude Code session in Herdr terminal t2j6. Read `hc --skill` before driving terminals.
- Work only in ~/dev/utils/docket-targetbranch on feat/docket-v2x-target-branch. One writer per worktree. Start no child agents unless this brief explicitly authorizes them. Authorized without asking: the fresh test sessions this brief requires, as read-only interactive pi (`hc run --bg`, `pi --model google-ai-ultra/gemini-4-neon --tools read --no-mcp --no-skills --no-context-files --no-session`) labelled `scratch=1` and `ticket=docket-v2x`, at most five at a time. No other child sessions.
- Run one heavy command at a time (full suites, compiles, bundlers) under `nice -n 19`. Cap parallel jobs at about a quarter of the machine’s cores using the stack’s settings (e.g. `CARGO_BUILD_JOBS`, `RUST_TEST_THREADS`, `mix test --max-cases`, `-j`). Run focused tests while working. Use the Done when command for the final gates.
- Never push, open a PR or merge. Commit policy: granular commits authorized here. The coordinator owns publication.
- Use only the ticket repo's offline ticket and document commands: `docket`, run in the main checkout ~/dev/utils/docket (see the `tickets` skill's Ticket tool rule). Never run a tracker's service verbs or start its units. Never run `docket question`, `docket hold`, `docket release` or `docket go` on the real repo from a build. Use a scratch repo for probes.
- Never run `hc` with `XDG_RUNTIME_DIR` changed.
- Start every terminal with `hc run --label ticket=docket-v2x --label scratch=1` so retire can find it in any space.
- Never stop or restart herdr-core or quit Herdr. Never interrupt or kill a terminal you did not start. Terminal removal belongs to the coordinator: stop your own test sessions with `hc kill`, one plain command per line, and list their addresses in the report. Send only to your coordinator or your own authorized children.
- If a guard refuses a command, read the refusal. If it states the accepted form, use that form; otherwise do not route around it in any form, and report the exact command and refusal. Run `git commit` as its own command with `git -C <literal path>`, never chained after `cd` or other commands.
- A question for Ryan goes to the coordinator: `hc send t2j6 "[docket-v2x question] <question, options and recommendation>"`. Then wait for the answer in your own terminal; do not guess on anything that changes what gets built. Silence is not an answer.
- For `Design round: mockups only`, produce only `design-pack` views under ~/dev/utils/docket/builds/docket-v2x/ and throwaway prototype commits on this branch. Leave separate PNGs for every option in this worktree’s `.pi/design/TICKET/NAME/FILE.png`. Run `hc send t2j6 "[docket-v2x images] <folder and proposed option/change names>"` for the coordinator to publish images only. Wait for the `pr-assets` commit. Report the folder, option → change mapping and each pinned URL on its own `Image: https://github.com/OWNER/REPO/blob/FULL_COMMIT/TICKET/NAME/FILE.png?raw=true` line in evidence order. No product build or Try it.
- If work would change what a user sees beyond the Design section, stop. Send the coordinator a question describing what would change. The coordinator marks the ticket and re-asks. Do not build it or change labels to bypass review.
- Write your report to ~/dev/utils/docket/builds/docket-v2x/report-r2.md, not inside this worktree. Then run `hc send t2j6 "[docket-v2x report] ~/dev/utils/docket/builds/docket-v2x/report-r2.md"`.
- If a report or question send is refused or fails, stay in this turn. Retry the same plain `hc send` every 3 minutes until delivered or 20 retries (one hour). Check `hc read` first if delivery is uncertain. Never use `--force`: it can answer the coordinator's dialog.
- After an hour of failed retries, stop and report the blocker locally with the retained report path or question.
- If the coordinator re-announces its address, use that address for subsequent questions and reports.

## Goal
Build docket-v2x (D2 of linked code repos) with the owner's pick "Grouped": in a linked repo, only pull requests into the link's work branch can be approved. Others show no Approve, sit below a muted "Other target branches" heading with "You merge and deploy this one yourself.", and the approval check answers "not approved" for them, even for an approval recorded earlier.


## Read first
- `AGENTS.md`; `docket show docket-v2x` and `docket show docket-uh3` in the main checkout `~/dev/utils/docket`.
- The pick: `docket question show docket-q-159bdbde1e192779` and the mockup report `builds/docket-v2x/report.md`.
- D1 (merged, PR 329): `code_repo` and `work_branch` in docket.toml, `docket branch --json`.
- `docs/specs/docket.md` decisions 18–21 (merge approval), the approval verdict (`approves`) and `docket pull show --json`, which the merge guards in dotfiles and skills read.


## Tickets
docket-v2x. The coordinator has claimed the tickets. Do not change ticket status.
The coordinator creates new tickets in the main checkout and closes them after verification. Report discovered work rather than creating tickets here.

## Skills
- `tdd`: the window refuses separately from the check, each with tests (ticket: "An approved pull request whose target changes on the forge stops being approved").
- `verify-merge` after changing the approval verdict or its inputs: run it and report the result.
- Captures with `Request::Shot`, made-up data, matching the Grouped pictures (dark-658, light-658, dark-1198, light-1198), each change with its own Before.
- `code-review` (Standards, Spec, Risk: this is the merge approval path).

- `verify-before-claiming` before writing the report.
- `code-review` on your diff against 7c5c9450d97f17372f8ccf8cbabefc59e30115af: Standards then Spec (the tickets above), plus Risk for persistence, wire formats, public APIs, shared config or concurrency. Run axes in this session, without subagents. Fix Critical and Important findings before the final gate.

## Decisions already made
- Grouped, as pictured (owner, docket-q-159bdbde1e192779); copy "You merge and deploy this one yourself." and heading "Other target branches · N".
- Repos without a link don't change. The "N waiting" count counts only approvable pull requests.
- If `docket pull show --json` gains or changes a field the dotfiles or skills guards read, stop and tell me before changing it.


## Scope and boundaries
- Branch `feat/docket-v2x-target-branch` in worktree `~/dev/utils/docket-targetbranch`, from the current integration tip. Never push or open a pull request.
- Never use `--owner` against the real store.
- Questions as `[docket-v2x question] ...` with `hc send t2j6`. If a guard blocks a command, ask me.


## Browser checks
None.

For a registered app, use `devserve`. It finds the app folder from anywhere in the worktree. If it lists several apps, choose the one under test. For user-facing work, start from this worktree with `DEVSERVE_OWNER=try-it-docket-v2x devserve up`; otherwise use the launch owner docket-targetbranch. Confirm `devserve ls --json` shows this worktree and owner; report unit, URL, database and browser evidence. Report startup or ownership failure rather than improvising a server. For user-facing work, use `walkthrough` to write `builds/docket-v2x/walkthrough.json`, seed this preview and run `walkthrough record` against it. Leave the preview running for coordinator close-out; screenshots remain required.
For an unregistered app, use separate ports and a database unique to this worktree. Registration needs operator approval.

## Build loop
Send material blockers to the coordinator with `hc send`. Work until every done criterion holds. Hand off early only near the context limit (above about 85%), at a clean, green point, with a precise list of what remains; a table without its executor is not a stopping point. A partial report must say partial.

## Design
docket-v2x docket-q-159bdbde1e192779 4d0abdc7da7adfcec1a23d616f2a62488727107839fd460cbd867c46270e7326 Grouped


## Done when
- Before the full gate, ask `[docket-v2x question] gate?` (gates run one at a time); run it with `closeout.py gate docket-v2x --gate 'nice -n 19 env CARGO_BUILD_JOBS=3 RUST_TEST_THREADS=3 scripts/gate.sh'` from the main checkout.
- Don't commit `builds/docket-v2x/pr.md`. Put captures, `evidence/manifest.json` (change, before, after; a distinct before per change) and the `Captured: <tip> <head>` line in the main checkout's `builds/docket-v2x`, captured at your final head.
- Report sent as `[docket-v2x report] PATH`.
- After the final commit, record the listed gates for the paths you touched: `(cd "~/dev/utils/docket" && python3 ~/dev/utils/skills/skills/dispatch/scripts/closeout.py gate docket-v2x --gate '<command>')`. Repeat `--gate` in order, one per command, no secrets. It runs in ~/dev/utils/docket-targetbranch. Report the exact command list and passing HEAD. If a gate fails, fix it and repeat at the new HEAD.

## Report back
Write one file at the standing-rules report path:
- Coordinator marked this brief `Small` under Done when: use the `pr` skill’s format only (Summary, Evidence, Merge Danger), then append `## Review notes` with findings per axis and anything unverified. The coordinator creates `pr.md`.
- Otherwise: what changed, evidence, review findings per axis (fixed and open), remaining work, commit SHA(s) if any, and final gate output.

For either format, include a `## Try it` block for user-facing work: preview unit, owner and URL; walkthrough JSON path; seed commands with preview database settings; recording command, result and video path. Then send the report path as specified above.
