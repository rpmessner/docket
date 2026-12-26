# Brief: docket-e7x.7

## This build
- Ticket: docket-e7x.7
- Coordinator: Herdr terminal t5cg
- Worktree: ~/dev/utils/docket-worktrees/docket-e7x.7-no-downgrade on fix/docket-e7x.7-no-downgrade
- Main checkout (ticket repo): ~/dev/utils/docket
- Build name (launch owner): docket-e7x.7-no-downgrade
- Base: 7a422b75ccd0770afece2a6110f3cbfde73ea1b8
- Report: ~/dev/utils/docket/builds/docket-e7x.7/report.md
- Test-session model: openai-codex/gpt-6.2-sol

## Goal
The Mac updater never installs a docket older than the one already on the machine, including one the owner installed by hand. After a hand install, it reports that state and the command that hands the install back to the updater, instead of failing as "unmanaged" on every retry. Ticket: docket-e7x.7 (`docket show docket-e7x.7`).


## Read first
- `docket show docket-e7x.7`: its How to check list is the acceptance test.
- `scripts/managed.py` (`legacy()`), `scripts/updater.py` (`Updater.check`) and `scripts/mac/test_install.py`, as on main. docket-e7x.4 (build PATH fix) has just merged there.
- `docs/coordinator.md` is the coordinator's; don't edit it.


## Tickets
docket-e7x.7

## Skills
- `tdd`, at the `Updater.check` / `managed.legacy()` seam, with a real temporary Git repository for ancestry: a legacy install at commit B and a target at A, an ancestor of B, is refused with both commits named. A target that descends from B is accepted.
- The same with identities matching enrollment (as after a re-enroll): the refusal still holds.
- A hand install that differs from enrollment reports its own state and the re-enroll command once, not a failed retry each time.
- `verify-before-claiming` before the report.


## Decisions already made
- The installed revision is the app's `DocketCommit`, or else the CLI probe's `revision`.
- If the target's history can't be read, refuse; never guess.
- Managed-to-managed upgrades stay generation-based.
- No agent work on any Mac: tests run here, on Linux, with temporary directories. Don't contact Mac sessions.
- `scripts/` holds protected files, and this pull request is where the owner approves them. If a hook refuses an edit, stop and send t5cg the refusal text, including any fingerprint it prints. Don't work around it.


## Scope and boundaries
In: `scripts/managed.py`, `scripts/updater.py`, `scripts/mac/test_install.py`.
Out: enrollment consent and revocation (docket-2ht.4), the build PATH (docket-e7x.4), the install lock (docket-e7x.8), anything in the skills repo.
Running siblings: none editing these files. Prefix cargo with `nice -n 19 env CARGO_BUILD_JOBS=3 RUST_TEST_THREADS=3`.


## Browser checks
None.


## Design
None: nothing a user sees changes.


## Done when
- The tests above fail before the change and pass after: `python3 -m unittest discover -s scripts/mac -p test_install.py` (or the repo's existing runner for it).
- Final gate, run once from the main checkout's root: `cd ~/dev/utils/docket && timeout 3600 python3 ~/.agents/skills/dispatch/scripts/closeout.py gate docket-e7x.7 --gate-timeout 3300 --gate 'nice -n 19 env CARGO_BUILD_JOBS=3 RUST_TEST_THREADS=3 scripts/gate.sh'`. A timeout spent entirely in the gate queue is not a failure: rerun it.
- Report with the red and green test names, the exact refusal and hand-install messages as built, and `## Review notes`. Send `[docket-e7x.7 report] PATH` to t5cg. Don't push.
- After the final commit, record the listed gates for the paths you touched: `(cd "~/dev/utils/docket" && python3 ~/dev/utils/skills/skills/dispatch/scripts/closeout.py gate docket-e7x.7 --gate '<command>')`. Repeat `--gate` in order, one per command, no secrets. It runs in ~/dev/utils/docket-worktrees/docket-e7x.7-no-downgrade. Report the exact command list and passing HEAD. If a gate fails, fix it and repeat at the new HEAD.
