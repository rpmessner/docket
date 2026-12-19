# docket-k89 report

## Summary

Adopts the skills draft as docket's repo factory file and makes `docs/coordinator.md` say builds launch through dispatch's `launch.py`.

- `.factory/imports/house.yaml` (new). Draft corrected in two places:
  - **Mac review note** rewritten. Docket never runs the hosted `.github/workflows/macos.yml`. A change to macOS behaviour needs a passing work_mac result for the exact head: the work_mac docket session runs `scripts/mac/check.sh --full` and reports per step under a request ID (`docs/specs/mac-routine.md`). A Verify (Mac) row is an owner step with `--machine work_mac`. Builds never open or capture a window on macOS.
  - **Integrate note** now reads "The owner merges the integration pull request into main." No pronoun.
  - Other notes kept as drafted. They match `docs/coordinator.md`, and the protected-file list matches its Closing out step 3.
- `docs/coordinator.md`, Launching a build: steps 2, 4 and 6 now name `launch.py prepare`, `fill` and `start`, plus `go` as the one-call form. `git worktree add` and bare `hc run` are called out as not to be used. "Launch everything that is ready at once" now reads as one `launch.py` command after another, per dispatch's `launch.md`.

No user-visible change. Design: None.

## Evidence

- Before: `python3 ~/dev/utils/skills/skills/dispatch/scripts/repo_factory.py --require` in the worktree → `missing repo factory file ... .factory/imports/house.yaml`, exit 1.
- After: same command → `Repo: rpmessner/docket (...)`, lists the five differences, exit 0. The remote check passes (`git@github.com:rpmessner/docket.git`).
- Stage names checked against the shared factory (`~/dev/utils/skills/factory/factory.yaml`): prepare, build, review, integrate all exist.
- Gate, under the shared lock, from the main checkout, at HEAD `b43f391e`:
  `flock /tmp/claude-1000/s/154433767668/scratchpad/gate.lock timeout 3600 python3 ~/.agents/skills/dispatch/scripts/closeout.py gate docket-k89 --gate 'nice -n 19 env CARGO_BUILD_JOBS=3 RUST_TEST_THREADS=3 scripts/gate.sh'`
  → `check_gate docket-k89: ok`, `gates chore/docket-k89-factory-file: ok`, exit 0. Full output was not kept beyond closeout's summary; the run log is at `/tmp/docket-k89-gate.out`.
- Recorded gate after the final commit, from the main checkout:
  `closeout.py gate docket-k89 --gate 'python3 ~/dev/utils/skills/skills/dispatch/scripts/repo_factory.py --require'`
  → `check_gate docket-k89: ok`, `gates chore/docket-k89-factory-file: ok`.
- Worktree after commits: clean (`git status --short` empty).

Commits on `chore/docket-k89-factory-file` (base `a68ab306`), not pushed:
- `7648d022` chore(docket-k89): add repo factory file from the skills draft
- `b43f391e` docs(docket-k89): launch builds through dispatch launch.py

## Merge Danger

**Door:** two-way. Deleting `.factory/imports/house.yaml` restores today's behaviour (dispatch runs on the shared factory alone).

**Blast Radius:** low for builds. Once the file is on the integration branch, `launch.py prepare` and `go` refuse while it is invalid. It validates now, but a later edit that breaks it blocks every docket launch until fixed. Docs only otherwise.

## Review notes

Axes were run in this session, with no subagents. Standards, Spec and Risk.

**Standards**
- Fixed: none needed.
- Open, minor: the two new launch lines in `docs/coordinator.md` (steps 2 and 6) run past the file's usual ~105-column wrap. Cosmetic; left so the gate is not rerun for a wrap.

**Spec** (ticket docket-k89, Notes corrections)
- Mac note corrected: done.
- Integrate note pronoun removed: done.
- "The coordinator already launches through launch.py, so no launcher move is needed; docs/coordinator.md may need updating": the doc did describe a manual `git worktree add` + `hc run` path. Updated as described above.
- "AGENTS.md no stage key": not changed. No `stage` key added to any ticket file. See contradiction 1.

**Risk**
- Persistence and wire formats: the factory file is read by `launch.py` and `repo_factory.py`. It is validated by the house checker and passes. No protected files were touched (no lint tables, `guard/`, `scripts/`, `clippy.toml`, `deny.toml`, `rustfmt.toml`, `boundary.rs`).
- Public API, shared config, concurrency: no code change. The factory file is shared config only through dispatch, which reads it per launch.
- Nothing Critical or Important found; nothing needed a fix round.

**Unverified**
- `launch.py prepare`, `fill`, `start` were not run on this build (it would start a build). The coordinator doc now describes them from `launch.md` and `launch.py --help`, not from a live run.
- The claim that `launch.py start` logs the stage and terminal in `loop.md` comes from reading `loop_record.record_terminal` and the stage log in this build's own `loop.md`. Not exercised here.
- The "ticket file copy" step still relies on the coordinator: `launch.py` has no copy step, so the doc keeps it as a manual step 3.
- Build-launch check from the ticket's "How to check" (a build launches with the file in place) not run; that is for the coordinator at launch time.

**Contradictions for the coordinator**
1. The main-checkout ticket `tickets/docket-k89.md` has `stage: "build"` in its frontmatter, and AGENTS.md says ticket files carry no `stage` key. I did not edit the ticket. The factory note's question ("does the docket window need a ticket stage key?") stays open until you decide.
2. Dispatch's `launch.md` says "launch sequentially", while the old coordinator doc said "launch everything that is ready at once". Reconciled in the doc as sequential `launch.py` commands; the parallel-build policy is unchanged.
3. The ticket note said the coordinator "already launches through dispatch's launch.py". That was true of dispatch's skill, not of `docs/coordinator.md` as it stood. Fixed in the doc.

**Remaining work:** none in this worktree. Pushing the branch and opening the pull request into the integration branch are for the coordinator.

**Test sessions:** none started. No `hc kill` needed.
**Preview / Try it:** not applicable; nothing a user sees changes.
