# Brief: docket-1ph.6

## This build
- Ticket: docket-1ph.6
- Coordinator: Herdr terminal t5cg
- Worktree: ~/dev/utils/docket-worktrees/docket-1ph.6-phone-approve on feat/docket-1ph.6-phone-approve
- Main checkout (ticket repo): ~/dev/utils/docket
- Build name (launch owner): docket-1ph.6-phone-approve
- Base: dff287d4e264a7c65d46cad04648acd7ebeb37ea
- Report: ~/dev/utils/docket/builds/docket-1ph.6/report.md
- Test-session model: google-ai-ultra/gemini-4-neon

## Goal
Build docket-1ph.6: in the verified owner-only setup, Approve a pull request from the phone inbox for exactly the head shown. Ticket: `docket show docket-1ph.6`.


## Read first
- `AGENTS.md`; `docket show docket-1ph.6`; `docs/specs/phone-inbox.md` (decision 5) and `docs/specs/phone-inbox.design.md`.
- The read-only inbox from docket-1ph.4 (merged as #588: `docket inbox`), the owner-boundary check (docket-1ph.2) and the shared Approve operation (docket-1ph.3); the window's Approve path. Use them, don't rebuild them.


## Tickets
docket-1ph.6

## Skills
- `tdd` at the shared Approve operation and the inbox state machine: details show project, title, URL, review references and the full head; Approve needs a separate deliberate confirmation and is never the default; at save time docket rereads the pull request live and rechecks head and eligibility as the window does, passing only the displayed head.
- On a fake forge: approve head A, and `docket pull show` reports A and owner_approved, with the merge guard accepting only its normal pinned command at A (never run a live merge). Advance to B before confirmation or the live check: no receipt for A or B, the refusal "Pull request changed. Nothing approved. Review the new head.", and B on redraw. Existing carries, stale approvals and other verdicts unchanged.
- `verify-merge` (required: this touches approval) and `verify-before-claiming`.


## Decisions already made
- Visual change: No. Extend the inbox's existing look.
- The phone never merges. The merge verdict, merge command, receipt format and carries don't change.


## Scope and boundaries
In: phone Approve and its tests, and a `## Try it` with a fake forge. Out: question and step writes (docket-1ph.5, building now in the same inbox code: keep edits small and say which shared lines you touched).
Running siblings: docket-1ph.5, docket-1ph.10, docket-ys4. Prefix cargo with `nice -n 19 env CARGO_BUILD_JOBS=3 RUST_TEST_THREADS=3`. `git fetch` can fail from builds; use cached `origin/main`. Never approve a real pull request: tests use a fake forge.


## Browser checks
None.


## Design
None: nothing a user sees changes.


## Done when
- Tests above and verify-merge pass.
- Final gate, run once from the main checkout's root: `cd ~/dev/utils/docket && timeout 3600 python3 ~/.agents/skills/dispatch/scripts/closeout.py gate docket-1ph.6 --gate-timeout 3300 --gate 'nice -n 19 env CARGO_BUILD_JOBS=3 RUST_TEST_THREADS=3 scripts/gate.sh'`.
- Report in the `pr` format with `## Review notes`; no owner names. Send `[docket-1ph.6 report] PATH` to t5cg. Don't push.
- After the final commit, record the listed gates for the paths you touched: `(cd ~/dev/utils/docket && python3 ~/dev/utils/skills/skills/dispatch/scripts/closeout.py gate docket-1ph.6 --gate '<command>')`. Repeat `--gate` in order, one per command, no secrets. It runs in ~/dev/utils/docket-worktrees/docket-1ph.6-phone-approve. Report the exact command list and passing HEAD. If a gate fails, fix it and repeat at the new HEAD.
