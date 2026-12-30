# Brief: docket-p9m.19.5

## This build
- Ticket: docket-p9m.19.5
- Coordinator: Herdr terminal t805
- Worktree: ~/dev/utils/docket-worktrees/docket-p9m.19.5-pilot-review on research/docket-p9m.19.5-pilot-review
- Main checkout (ticket repo): ~/dev/utils/docket
- Build name (launch owner): docket-p9m.19.5-pilot-review
- Base: 30602ff23f8e89db94595f1f3fdb112a87aba8cb
- Report: ~/dev/utils/docket/builds/docket-p9m.19.5/report.md
- Test-session model: openai-codex/gpt-6.2-sol

## Goal
docket-p9m.19.5, first half: review the score-only collision week against the spec's measures and write the owner a short, plain decision brief on whether to enforce collision blocking for one week. Do not enable enforcement in this build. The coordinator files the owner's question from your brief, and enforcement comes only after their answer (a later round).


## Read first
- `AGENTS.md`; `docket show docket-p9m.19.5` and `docket show docket-p9m.19.4` (its last note summarises the week) in `~/dev/utils/docket`.
- Spec `docs/specs/collision.md` and its design pack; `builds/docket-p9m.19/report.md` (slices) and `builds/docket-p9m.19.4/report.md` (the score-only setup, telemetry gaps and split rules).
- The week-end output: `builds/docket-p9m.19.4/week-end.json` (run 2026-12-28T00:13Z, pinned script b2752147, docket target `main`). The script: `scripts/collision_report.py`, notes in `docs/collision-report.md`.
- docket-p9m.19.3's result: what enforcement would switch on and how rollback works.


## Tickets
docket-p9m.19.5

## Skills
- `research`-style evidence: cite the JSON fields and per-PR audit records you rely on. Spot-check a sample of the 43 conflict send-backs (docket 17, skills 26) against the start-time verdicts in the slot history and mark each as would-have-blocked, would-not-have-blocked, or unknown, with why. Say how many you checked.
- If a report bug explains a measure (for example every hypothetical wait censored, every audit outcome unknown), show the cause in the records and propose the fix as a follow-up. Do not change the script in this round unless a fixture shows it miscounts; then make the fix test-first and rerun the week with the fix.
- `verify-before-claiming`.


## Decisions already made
- A second copy for a "before" comparison is built outside the worktree (under `/var/tmp/<build name>/` or the build's scratch folder), never under its `.pi/`.
- The owner decides. The ticket says enforcement stays off if the evidence is thin, and the reason is recorded.
- Say plainly what the week does and doesn't show. The week has 11.89 (docket) and 19.26 (skills) conflict send-backs per 100 landed, against p9m.7's 6.45 and 3.90. All hypothetical waits are censored, every audit outcome is unknown, and idle capacity is missing.
- Recommend one option, but don't hide the other.


## Scope and boundaries
- Stay in this worktree and branch; never push. Read-only on live records, scratch copies under `/var/tmp`. No grant, rank or merge-policy change. Use `nice -n 19` for heavy reads.
- Running siblings: docket-4a0 (gate lanes), docket-nwi.67 (grant notices, slot journal), docket-z06, docket-8xg.1 (pause), docket-n0r.8. None change collision scoring.


## Browser checks
None.


## Design
None: nothing a user sees changes.


## Done when
- `builds/docket-p9m.19.5/brief.md` in the main checkout, written for the owner in plain words: what the pilot would have prevented, what disjoint work it would have delayed, what's unknown and why, your recommendation, and the question with options (enforce one week / keep score-only and fix measurement first / stop). Max about 40 lines.
- report.md with method, the audit sample, any follow-ups (title, why, area), and `## Review notes`. Send `[docket-p9m.19.5 report] PATH`.
- If you changed code: final gate from the main checkout with `cd ~/dev/utils/docket && timeout 7500 python3 ~/.agents/skills/dispatch/scripts/closeout.py gate docket-p9m.19.5 --gate-timeout 7200 --gate 'nice -n 19 env CARGO_BUILD_JOBS=3 RUST_TEST_THREADS=3 scripts/gate.sh'`.
- After the final commit, record the listed gates for the paths you touched: `(cd ~/dev/utils/docket && python3 ~/dev/utils/skills/skills/dispatch/scripts/closeout.py gate docket-p9m.19.5 --gate '<command>')`. Repeat `--gate` in order, one per command, no secrets. It runs in ~/dev/utils/docket-worktrees/docket-p9m.19.5-pilot-review. Report the exact command list and passing HEAD. If a gate fails, fix it and repeat at the new HEAD.
