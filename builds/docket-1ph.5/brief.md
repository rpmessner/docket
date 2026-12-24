# Brief: docket-1ph.5

## This build
- Ticket: docket-1ph.5
- Coordinator: Herdr terminal t5cg
- Worktree: ~/dev/utils/docket-worktrees/docket-1ph.5-phone-writes on feat/docket-1ph.5-phone-writes
- Main checkout (ticket repo): ~/dev/utils/docket
- Build name (launch owner): docket-1ph.5-phone-writes
- Base: dff287d4e264a7c65d46cad04648acd7ebeb37ea
- Report: ~/dev/utils/docket/builds/docket-1ph.5/report.md
- Test-session model: google-ai-ultra/gemini-4-neon

## Goal
Build docket-1ph.5: in the verified owner-only setup, answer a question (confirm, text, single and multi choice, with the text alternative where allowed) or mark a step Done (optional result) or Cannot do (required reason) from the phone inbox in a Herdr terminal. Ticket: `docket show docket-1ph.5`.


## Read first
- `AGENTS.md`; `docket show docket-1ph.5`; `docs/specs/phone-inbox.md` (decision 4) and `docs/specs/phone-inbox.design.md`.
- The read-only inbox from docket-1ph.4 (merged as #588: `docket inbox`), the owner-boundary check (docket-1ph.2) and the shared owner operations (docket-1ph.3): use them, don't rebuild them.


## Tickets
docket-1ph.5

## Skills
- `tdd` at the shared owner operations and the inbox state machine: each write goes through a separate review and send action at the exact revision you saw; a concurrent desktop change wins through the stale-record checks; with an unavailable notice recipient exactly one record changes and the screen says saved, not delivered; text with action words or newlines submits nothing until the separate confirmation; with the boundary unproved every write shows "Owner access required" and never calls an owner writer.
- `principles` → state-machine-skeleton for the review/saving states; `verify-before-claiming`.


## Decisions already made
- Visual change: No. Extend the inbox's existing look; don't restyle it.
- Pictured design questions, research reviews, Approve (docket-1ph.6) and running a step's commands stay out.


## Scope and boundaries
In: phone inbox writes for questions and steps, their tests, and a `## Try it` with test data. Out: Approve (docket-1ph.6, building now in the same inbox code: keep edits small and say which shared lines you touched).
Running siblings: docket-1ph.6 (phone Approve), docket-1ph.10 (Review desk delivery), docket-ys4. Prefix cargo with `nice -n 19 env CARGO_BUILD_JOBS=3 RUST_TEST_THREADS=3`. `git fetch` can fail from builds; use cached `origin/main`. Never write to the owner's real docket records: tests and the try-it use scratch data.


## Browser checks
None.


## Design
None: nothing a user sees changes.


## Done when
- Tests above pass.
- A `## Try it` block: how to run the inbox against scratch test data and do each write.
- Final gate, run once from the main checkout's root: `cd ~/dev/utils/docket && timeout 3600 python3 ~/.agents/skills/dispatch/scripts/closeout.py gate docket-1ph.5 --gate-timeout 3300 --gate 'nice -n 19 env CARGO_BUILD_JOBS=3 RUST_TEST_THREADS=3 scripts/gate.sh'`.
- Report in the `pr` format with `## Review notes`; no owner names. Send `[docket-1ph.5 report] PATH` to t5cg. Don't push.
- After the final commit, record the listed gates for the paths you touched: `(cd ~/dev/utils/docket && python3 ~/dev/utils/skills/skills/dispatch/scripts/closeout.py gate docket-1ph.5 --gate '<command>')`. Repeat `--gate` in order, one per command, no secrets. It runs in ~/dev/utils/docket-worktrees/docket-1ph.5-phone-writes. Report the exact command list and passing HEAD. If a gate fails, fix it and repeat at the new HEAD.
