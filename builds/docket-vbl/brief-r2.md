# Brief: docket-vbl

## Standing rules
- You are a build session. Your coordinator is the Claude Code session in Herdr terminal t2j6. Read `hc --skill` before driving terminals.
- Work only in ~/dev/utils/docket-signedapproval on feat/docket-vbl-signed-far-approval. One writer per worktree. Start no child agents unless this brief explicitly authorizes them. Authorized without asking: the fresh test sessions this brief requires, as read-only interactive pi (`hc run --bg`, `pi --model google-ai-ultra/gemini-4-neon --tools read --no-mcp --no-skills --no-context-files --no-session`) labelled `scratch=1` and `ticket=docket-vbl`, at most five at a time. No other child sessions.
- Run one heavy command at a time (full suites, compiles, bundlers) under `nice -n 19`. Cap parallel jobs at about a quarter of the machine’s cores using the stack’s settings (e.g. `CARGO_BUILD_JOBS`, `RUST_TEST_THREADS`, `mix test --max-cases`, `-j`). Run focused tests while working. Use the Done when command for the final gates.
- Never push, open a PR or merge. Commit policy: granular commits authorized here. The coordinator owns publication.
- Use only the ticket repo's offline ticket and document commands: `docket`, run in the main checkout ~/dev/utils/docket (see the `tickets` skill's Ticket tool rule). Never run a tracker's service verbs or start its units. Never run `docket question`, `docket hold`, `docket release` or `docket go` on the real repo from a build. Use a scratch repo for probes.
- Never run `hc` with `XDG_RUNTIME_DIR` changed.
- Start every terminal with `hc run --label ticket=docket-vbl --label scratch=1` so retire can find it in any space.
- Never stop or restart herdr-core or quit Herdr. Never interrupt or kill a terminal you did not start. Terminal removal belongs to the coordinator: stop your own test sessions with `hc kill`, one plain command per line, and list their addresses in the report. Send only to your coordinator or your own authorized children.
- If a guard refuses a command, read the refusal. If it states the accepted form, use that form; otherwise do not route around it in any form, and report the exact command and refusal. Run `git commit` as its own command with `git -C <literal path>`, never chained after `cd` or other commands.
- A question for Ryan goes to the coordinator: `hc send t2j6 "[docket-vbl question] <question, options and recommendation>"`. Then wait for the answer in your own terminal; do not guess on anything that changes what gets built. Silence is not an answer.
- For `Design round: mockups only`, produce only `design-pack` views under ~/dev/utils/docket/builds/docket-vbl/ and throwaway prototype commits on this branch. Leave separate PNGs for every option in this worktree’s `.pi/design/TICKET/NAME/FILE.png`. Run `hc send t2j6 "[docket-vbl images] <folder and proposed option/change names>"` for the coordinator to publish images only. Wait for the `pr-assets` commit. Report the folder, option → change mapping and each pinned URL on its own `Image: https://github.com/OWNER/REPO/blob/FULL_COMMIT/TICKET/NAME/FILE.png?raw=true` line in evidence order. No product build or Try it.
- If work would change what a user sees beyond the Design section, stop. Send the coordinator a question describing what would change. The coordinator marks the ticket and re-asks. Do not build it or change labels to bypass review.
- Write your report to ~/dev/utils/docket/builds/docket-vbl/report-r2.md, not inside this worktree. Then run `hc send t2j6 "[docket-vbl report] ~/dev/utils/docket/builds/docket-vbl/report-r2.md"`.
- If a report or question send is refused or fails, stay in this turn. Retry the same plain `hc send` every 3 minutes until delivered or 20 retries (one hour). Check `hc read` first if delivery is uncertain. Never use `--force`: it can answer the coordinator's dialog.
- After an hour of failed retries, stop and report the blocker locally with the retained report path or question.
- If the coordinator re-announces its address, use that address for subsequent questions and reports.

## Goal
docket-vbl, in two stages: first generalise the signed far approval spec from "desktop approves on work_mac" to any paired direction and send it for review; after my go, build docket's side of it with the owner's Destination card.


## Read first
- `AGENTS.md`; `docket show docket-vbl` in the main checkout `~/dev/utils/docket`, all notes, especially instruction 265ad1d99ebd (any paired direction; the first real use is my_mac approving the desktop's docket, skills and dotfiles pull requests, recorded on the desktop where merges are checked).
- The spec: `~/dev/utils/docket/docs/specs/signed-far-approval.md` (untracked in the main checkout). Copy it into your worktree at the same path and commit it there.
- The owner's rules: `docket question show docket-q-48bf40d57af0249a` (trusted signer and protected verifier with agents confined; one click, tracked projects, 60 s challenge issued by the machine that records the approval; unpairing stops new writes; strict remote v2 receipt beside local v1, readers first).
- The card pick: `docket question show docket-q-474c0375bcb43510` (Destination) and the design round report `builds/docket-vbl/report.md`.
- `docs/specs/docket.md` decisions 18–21 (merge approval) and the `verify-merge` skill.
- Note from docket-4kb.13: the far card's actions should use the same kit busy button as the local pull request card.


## Tickets
docket-vbl. The coordinator has claimed the tickets. Do not change ticket status.
The coordinator creates new tickets in the main checkout and closes them after verification. Report discovered work rather than creating tickets here.

## Skills
- Stage 1: `tight-spec` (edit the existing spec, don't restart it). Generalise every "desktop"/"work_mac" role into "the approving window" and "the recording machine". Keep each owner rule; mark any place where generalising changes a rule as a question for the owner, don't decide it. Update the threat list for my_mac approving onto the desktop.
- Stage 2: `principles` → state-machine-skeleton for the approval flow (pairing, challenge, sign, verify, record), `tdd` at the existing approval and far tests, `verify-merge` after changing approval records or the merge check's inputs, `code-review` (Standards, Spec, Risk).
- Captures with `Request::Shot`, made-up data, matching the Destination pictures; Before and After for every change.

- `verify-before-claiming` before writing the report.
- `code-review` on your diff against 7c5c9450d97f17372f8ccf8cbabefc59e30115af: Standards then Spec (the tickets above), plus Risk for persistence, wire formats, public APIs, shared config or concurrency. Run axes in this session, without subagents. Fix Critical and Important findings before the final gate.

## Decisions already made
- Destination card (owner, docket-q-474c0375bcb43510); rules 1–3 of docket-q-48bf40d57af0249a.
- Any paired direction (owner, instruction 265ad1d99ebd).
- Local Approve and the local v1 record stay as they are. No copying approvals between machines. Option A (unsigned message) is not built.
- The merge checks in dotfiles and skills are separate tickets; report exactly what they need to read, don't edit those repos.


## Scope and boundaries
- Branch `feat/docket-vbl-signed-far-approval` in worktree `~/dev/utils/docket-signedapproval`, from the current integration tip. Never push or open a pull request.
- No pairing with real machines and no real keys: scratch homes and fakes only. Never use `--owner` against the real store.
- Questions as `[docket-vbl question] ...` with `hc send t2j6`. If a guard blocks a command, ask me.


## Browser checks
None.

For a registered app, use `devserve`. It finds the app folder from anywhere in the worktree. If it lists several apps, choose the one under test. For user-facing work, start from this worktree with `DEVSERVE_OWNER=try-it-docket-vbl devserve up`; otherwise use the launch owner docket-signedapproval. Confirm `devserve ls --json` shows this worktree and owner; report unit, URL, database and browser evidence. Report startup or ownership failure rather than improvising a server. For user-facing work, use `walkthrough` to write `builds/docket-vbl/walkthrough.json`, seed this preview and run `walkthrough record` against it. Leave the preview running for coordinator close-out; screenshots remain required.
For an unregistered app, use separate ports and a database unique to this worktree. Registration needs operator approval.

## Build loop
Send material blockers to the coordinator with `hc send`. Work until every done criterion holds. Hand off early only near the context limit (above about 85%), at a clean, green point, with a precise list of what remains; a table without its executor is not a stopping point. A partial report must say partial.

## Design
docket-vbl docket-q-474c0375bcb43510 f0a590a1d2ccd589b469ccd424c76442acda6819f5a9dc8fb93d9af330827b26 Destination


## Done when
- Stage 1: send `[docket-vbl spec] PATH` with a short list of what changed and any owner questions, then wait for my go before writing product code.
- Stage 2: before the full gate, ask `[docket-vbl question] gate?` (gates run one at a time); `nice -n 19 env CARGO_BUILD_JOBS=3 RUST_TEST_THREADS=3 scripts/gate.sh` exits 0; don't commit `builds/docket-vbl/pr.md`; captures and `Captured:` go in the main checkout's `builds/docket-vbl`.
- Report sent as `[docket-vbl report] PATH`, including what the dotfiles and skills merge checks must change.
- After the final commit, record the listed gates for the paths you touched: `(cd "~/dev/utils/docket" && python3 ~/dev/utils/skills/skills/dispatch/scripts/closeout.py gate docket-vbl --gate '<command>')`. Repeat `--gate` in order, one per command, no secrets. It runs in ~/dev/utils/docket-signedapproval. Report the exact command list and passing HEAD. If a gate fails, fix it and repeat at the new HEAD.

## Report back
Write one file at the standing-rules report path:
- Coordinator marked this brief `Small` under Done when: use the `pr` skill’s format only (Summary, Evidence, Merge Danger), then append `## Review notes` with findings per axis and anything unverified. The coordinator creates `pr.md`.
- Otherwise: what changed, evidence, review findings per axis (fixed and open), remaining work, commit SHA(s) if any, and final gate output.

For either format, include a `## Try it` block for user-facing work: preview unit, owner and URL; walkthrough JSON path; seed commands with preview database settings; recording command, result and video path. Then send the report path as specified above.
