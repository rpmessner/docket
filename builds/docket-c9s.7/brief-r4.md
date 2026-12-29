# Brief: docket-c9s.7

## This build
- Ticket: docket-c9s.7
- Coordinator: Herdr terminal t5cg
- Worktree: ~/dev/utils/docket-worktrees/docket-c9s.7-origin on feat/docket-c9s.7-origin
- Main checkout (ticket repo): ~/dev/utils/docket
- Build name (launch owner): docket-c9s.7-origin
- Base: b0731817059d58c9b8c74145e63ee9b9914a483e
- Report: ~/dev/utils/docket/builds/docket-c9s.7/report-r4.md
- Test-session model: google-ai-ultra/gemini-4-neon

## Goal
Build the owner's pick for docket-c9s.7, "Labelled". Each Work approvals row says who raised the ticket, from what (owner chat, Inbox message, a build's report) and when, on two aligned lines: "Raised by" (name and date) and "Source". Old tickets without a record keep "Filed <date>"; no guessing. Ticket: `docket show docket-c9s.7`.


## This round
Pull request #576 was approved, but it now has merge conflicts: docket-c9s.6 (#578, the "If approved now" queue hint) and docket-xg4.49 (#577) merged first, and c9s.6 also edits `crates/docket-window/src/go/view/context.rs` and `input_tests/new_decisions/context.rs`.

1. Merge cached `origin/main` (it must contain "Merge pull request #578" and "#577"; if it doesn't, tell me rather than guessing). Resolve the conflict so both features stay: c9s.6's muted queue hint under the Queue counts, and your Raised by / Source lines. Keep both sets of tests.
2. Recapture both changes (origin-1198-dark, origin-658-light) with before = that merged main and after = your final head; update `Captured:` and the manifest (a list of rows). If the fixture's rows now also show c9s.6's hint, that's expected.
3. Rerun the final gate once and send `[docket-c9s.7 report] PATH`.

No other changes.

## Read first
- `builds/docket-c9s.7/report.md` in the main checkout: the design round's findings, the proposed optional `provenance` front-matter map, `docket new --provenance`, keeping `discovered_from` separate, and the rollout constraint (the codec rejects unknown top-level keys: readers first). Its prototype is on branch `archive/design/docket-c9s.7-provenance`; guide only, don't merge.
- The picked design: `docket question show docket-q-46f8a3b94817178d --json`.
- The ticket front-matter codec in `crates/docket-core/src/`, `docket new` in `crates/docket-cli/src/`, and the Work approvals rows in `crates/docket-window/src/`.
- `docs/coordinator.md` is the coordinator's; don't edit it.


## Tickets
docket-c9s.7

## Skills
- `tdd`, red first: the codec round-trips a ticket with `provenance` and one without; `docket new --provenance '<json>'` stores it and rejects a malformed value with a plain message; the Work approvals row shows Raised by and Source for a ticket with provenance and "Filed <date>" for one without.
- `verify-before-claiming`.


## Decisions already made
- Exactly as pictured (Labelled): two aligned lines, one line taller per row.
- The caller supplies the raiser and source time; the filing agent and filing time are not substituted.
- Readers must accept the new key before any writer emits it, in the same change; say in the report how paired and older readers behave.


## Scope and boundaries
In: the provenance field, `docket new --provenance`, the row, tests. Out: back-filling old tickets; skills' callers (report the flag for skills to adopt).
Running siblings: docket-c9s.6 (Work approvals queue hint, same rows: expect overlap in the row code; keep your change narrow and say which files overlap), docket-1ph.16 (Answered history). Prefix cargo with `nice -n 19 env CARGO_BUILD_JOBS=3 RUST_TEST_THREADS=3`. `git fetch` can fail from builds; use cached `origin/main`.


## Browser checks
None.


## Design
docket-c9s.7 docket-q-46f8a3b94817178d b4df80642a5c17941a8d5614209d5da2aab0151b59cd3bdb1aad8533c3c764ca Labelled

## Done when
- The tests above fail before and pass after.
- Recapture the two pictured changes with the same names (origin-1198-dark, origin-658-light), before = main and after = your head. Private headless Sway, made-up data, launcher.json seeded only in the fixture home. Crop tightly. Write `builds/docket-c9s.7/evidence/manifest.json` with absolute paths, and give `Captured: <main> <head>`.
- Final gate, run once from the main checkout's root: `cd ~/dev/utils/docket && timeout 3600 python3 ~/.agents/skills/dispatch/scripts/closeout.py gate docket-c9s.7 --gate-timeout 3300 --gate 'nice -n 19 env CARGO_BUILD_JOBS=3 RUST_TEST_THREADS=3 scripts/gate.sh'`.
- Report with the red and green test names, the pictures, and `## Review notes`. Send `[docket-c9s.7 report] PATH` to t5cg. Don't push.
- After the final commit, record the listed gates for the paths you touched: `(cd "~/dev/utils/docket" && python3 ~/dev/utils/skills/skills/dispatch/scripts/closeout.py gate docket-c9s.7 --gate '<command>')`. Repeat `--gate` in order, one per command, no secrets. It runs in ~/dev/utils/docket-worktrees/docket-c9s.7-origin. Report the exact command list and passing HEAD. If a gate fails, fix it and repeat at the new HEAD.
