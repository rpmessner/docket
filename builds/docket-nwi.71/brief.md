# Brief: docket-nwi.71

## This build
- Ticket: docket-nwi.71
- Coordinator: Herdr terminal t805
- Worktree: ~/dev/utils/docket-worktrees/docket-nwi.71-document-gates on chore/docket-nwi.71-document-gates
- Main checkout (ticket repo): ~/dev/utils/docket
- Build name (launch owner): docket-nwi.71-document-gates
- Base: c79c12e1fe1c61bfb2c8da2d3ffa310189b5f41c
- Report: ~/dev/utils/docket/builds/docket-nwi.71/report.md
- Test-session model: openai-codex/gpt-6.2-sol

## Goal
docket-nwi.71: declare docket's `[document_gates]` in `.agents/closeout.toml`. Then a pull request that changes only notes, docs or build records runs cheap document checks instead of the full hour-long gate in gate, publish and regate.


## Read first
- `AGENTS.md`; `docket show docket-nwi.71` in `~/dev/utils/docket`.
- `~/.agents/skills/dispatch/closeout.md`, section "document gates", and the implementation in `~/.agents/skills/dispatch/scripts/closeout.py` (sk-6r4.2, skills PR 420): matching rules, how excludes work, receipt `docs_only`.
- docket's existing `.agents/closeout.toml`, if there is one, and `scripts/gate.sh`.
- Which docs tests or tools read: grep the crates, scripts and `.agents/skills/verify-*` for paths under `docs/`, `notes/` and `builds/` (spec files parsed by tests, fixtures, consumer contract docs). Also `docket check`, which reads `tickets/` and build records.


## Tickets
docket-nwi.71

## Skills
- Evidence by real runs in scratch branches, not unit tests of skills code:
  - a notes-only branch regates with only the document commands, and its receipt marks docs_only;
  - a branch touching one excluded doc runs the full plan;
  - a branch touching a `.rs` file runs the full plan.
- Use `closeout.py gate` against scratch tickets or a dry mode if it has one. Don't publish or push anything.
- `verify-before-claiming`.


## Decisions already made
- A second copy for a "before" comparison is built outside the worktree (under `/var/tmp/<build name>/` or the build's scratch folder), never under its `.pi/`.
- Paths: `notes/**/*.md`, `docs/**/*.md`, `builds/**/*.md`, and the PNG/JSON evidence under `builds/` if the matcher allows it. Exclude every path a test, verify script or `docket check` reads.
- Commands: cheap and meaningful: `docket check` (with the main checkout's docket or the built one, whichever the gate uses) and `git diff --check`. Nothing that compiles.
- No change to skills code. If the matcher needs something it lacks, report it.


## Scope and boundaries
- Stay in this worktree and branch; never push. Temp under `/var/tmp`.
- Running siblings: docket-nwi.70, docket-boo.14, docket-z06, docket-4a0 (which edits `scripts/gate_slot.py`; don't touch it).


## Browser checks
None.


## Design
None: nothing a user sees changes.


## Done when
- The three scratch runs above, with their receipts quoted.
- Before the final gate, run fmt, `cargo clippy --workspace --all-targets -- -D warnings` (niced, CARGO_BUILD_JOBS=3) and `scripts/lint-floor` if present, and fix any failure before queueing.
- Final gate, recorded from the main checkout:
  `cd ~/dev/utils/docket && timeout 9000 python3 ~/.agents/skills/dispatch/scripts/closeout.py gate docket-nwi.71 --gate-timeout 8400 --gate 'nice -n 19 env CARGO_BUILD_JOBS=3 RUST_TEST_THREADS=3 scripts/gate.sh'`
- Report with the declaration, why each exclude is there, `## Try it` and `## Review notes`. Send `[docket-nwi.71 report] PATH`.
- After the final commit, record the listed gates for the paths you touched: `(cd ~/dev/utils/docket && python3 ~/dev/utils/skills/skills/dispatch/scripts/closeout.py gate docket-nwi.71 --gate '<command>')`. Repeat `--gate` in order, one per command, no secrets. It runs in ~/dev/utils/docket-worktrees/docket-nwi.71-document-gates. Report the exact command list and passing HEAD. If a gate fails, fix it and repeat at the new HEAD.
