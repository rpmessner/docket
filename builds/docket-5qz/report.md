# Report: docket-5qz

## Recommendation
Keep tickets beside the code for now. Fix the volume and delay inside today's layout first: the filed `~`, commit-less and no-pictures tickets, plus `records_merge = true` so a records pull request needs no Approve. If records still wait too long after that, take option B (an orphan `records` branch checked out at `tickets/`, committed and synced by docket), not a separate repository. The trial shows B works (sync in seconds, different sections merge, same-line edits stop and keep the local commit, different tickets never clash, back-out is one merge commit), but it breaks readers that treat `tickets/` as a path inside the code repository: guards (`checkout_record`), `closeout.py` record paths, build worktrees (need a link), and `git grep`/`fd` (not `rg`). Settings (n0r.9) can share the sync loop but not the store. Specs stay with code; briefs, reports and loop logs would move with tickets.

## What changed
- `notes/2026-12-25-research-tickets-own-branch.md`: options A, B and C, all six Details questions, comparison table, trial output.
- `scripts/tickets-branch-trial.sh`: the trial.
- Commit `f0e913ae` on `docs/docket-5qz-ticket-branch`. Nothing pushed.

## Rerun the trial
`scripts/tickets-branch-trial.sh [scratch-dir]` from the worktree (default: `mktemp -d` under `$TMPDIR`). It touches no real repository. Output is in the note.

## Evidence
- Final gate: `cd ~/dev/utils/docket && timeout 7500 python3 ~/.agents/skills/dispatch/scripts/closeout.py gate docket-5qz --gate-timeout 7200 --gate 'nice -n 19 env CARGO_BUILD_JOBS=3 RUST_TEST_THREADS=3 scripts/gate.sh'` → `gates docs/docket-5qz-ticket-branch: ok`, EXIT=0, at HEAD `f0e913ae`.
- `docket check`: valid, no errors.

## Review notes
- Standards: docs and one shell script only; no code, hook, skill or real ticket changed. Files placed via `docket doc path`.
- Spec: every Details question has an answer in the note, with a fair case for keeping today's layout.
- Risk: none for persistence or shared config; the trial uses a scratch repository.
- Unverified: owner question after a sync conflict, lock contention between docket processes, offline behaviour, and the real guards against a nested `tickets/` repository (marked [I] in the note). The 759/2,273, 108-hour, 727-file and 112/125 MB figures come from the ticket and question text, not re-measured. I did re-measure 650 ticket files, 3339 build files and 1448 uncommitted entries (1424 `builds/`, 20 `tickets/`).
- Fixed during the build: first draft of the trial put a nested `tickets/tickets/` folder, and its go-back step did not restore the `tickets/` prefix; both corrected before the recorded run.
- Scratch trial directories under the session scratchpad are left in place (no deletion by me).
