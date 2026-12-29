# Brief: docket-nwi.63

## This build
- Ticket: docket-nwi.63
- Coordinator: Herdr terminal t805
- Worktree: ~/dev/utils/docket-worktrees/docket-nwi.63-wait-tails on research/docket-nwi.63-wait-tails
- Main checkout (ticket repo): ~/dev/utils/docket
- Build name (launch owner): docket-nwi.63-wait-tails
- Base: 0d061683ebaf2460c65cac62e08e16584f37658c
- Report: ~/dev/utils/docket/builds/docket-nwi.63/report.md
- Test-session model: openai-codex/gpt-6.2-sol

## Goal
docket-nwi.63: find why build-slot waits ran long in the first live week. Slot-wait p90s were docket 4 h 2 min, skills 1 h 1 min, dotfiles 43 min and foreman 53 min, against a 10-minute target. Name the cause of each long tail, with evidence from the history, before anyone changes the rules.


## Read first
- `AGENTS.md`; `docket show docket-nwi.63` and `docket show docket-nwi` in `~/dev/utils/docket`.
- `builds/docket-nwi.22/report.md` and its note `notes/2026-12-27-check-build-slots-live-week.md` in the docket-nwi.22 worktree (`~/dev/utils/docket-worktrees/`, branch `docs/docket-nwi.22-live-week`). The note has the projection script and the per-kind rows; its PR is not merged yet.
- Spec `docs/specs/build-slots.md` and pack `docs/specs/build-slots.design.md`: guarantees, lending, ranking, grant expiry.
- The slot history and capacity code in docket-core, read-only.


## Tickets
docket-nwi.63

## Skills
- Analysis: no code changes. If you find a bug, describe it with the evidence and stop; a fix becomes its own ticket.
- `diagnosing-bugs` for the method: form hypotheses, then confirm each one against the history. Check full capacity, grant lapses (granted but not started by the deadline), gaps between rank reads, and whether a coordinator was slow to redeem a grant.
- `verify-before-claiming` for every figure.


## Decisions already made
- A second copy for a "before" comparison is built outside the worktree (under `/var/tmp/<build name>/` or the build's scratch folder), never under its `.pi/`.
- Read-only: work on a snapshot copy of the history under `/var/tmp`; change no slot records, grants, holds or limits.
- Start with the tails docket-nwi.22 named: new starts and design rounds in docket, new starts in skills and foreman, new starts and fix rounds in dotfiles.
- No machine names, work-project names or paths in the note.


## Scope and boundaries
- Stay in this worktree and branch; never push. Temp files under `/var/tmp`. Write files with the edit tool only.
- Running siblings: docket-nwi.64 (time window and project totals for `docket capacity report`), docket-geg (zbus advisory), docket-n0r.16, docket-n0r.8 (design round), docket-n0r.7 and docket-n0r.9 (merge rounds).


## Browser checks
None.


## Design
None: nothing a user sees changes.


## Done when
- A note `notes/2026-12-27-research-slot-wait-tails.md` names each long tail's cause, with the history evidence and the commands that produced it, and proposes changes ranked by expected effect.
- Final gate, recorded from the main checkout: `cd ~/dev/utils/docket && timeout 7500 python3 ~/.agents/skills/dispatch/scripts/closeout.py gate docket-nwi.63 --gate-timeout 7200 --gate 'nice -n 19 env CARGO_BUILD_JOBS=3 RUST_TEST_THREADS=3 scripts/gate.sh'`. It may fail only on cargo-deny RUSTSEC-2026-0724 until docket-geg merges; if so, say so in the report.
- Report with the causes, proposed follow-ups (I file them) and `## Review notes`. Send `[docket-nwi.63 report] PATH`.
- After the final commit, record the listed gates for the paths you touched: `(cd ~/dev/utils/docket && python3 ~/dev/utils/skills/skills/dispatch/scripts/closeout.py gate docket-nwi.63 --gate '<command>')`. Repeat `--gate` in order, one per command, no secrets. It runs in ~/dev/utils/docket-worktrees/docket-nwi.63-wait-tails. Report the exact command list and passing HEAD. If a gate fails, fix it and repeat at the new HEAD.
