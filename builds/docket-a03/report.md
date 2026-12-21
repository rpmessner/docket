# docket-a03 report: register a work branch before docket.toml reaches the default branch

Branch `feat/docket-a03-work-branch-registration`, HEAD `63314e6729b56ac0bd14f8a0993feb229ed126ec`. I merged the integration tip `aac3ae3a` (a fast-forward) before building, as asked.

Commits:
- `6a413111` feat(docket-a03): register a work branch before docket.toml reaches the default branch
- `f85e302b` docs(docket-a03): describe the work-branch registration
- `63314e67` test(docket-a03): other store readers accept the registration

## Decision: a local registration, not docket.toml read from a named branch

I went with a local registration: `docket work-branch <branch> --owner` and `docket work-branch --clear --owner`. It stores one name in `<git common dir>/docket/work-branch`, next to `build-limit`.

Why not read docket.toml from a named work branch:
1. **It still needs a local setting.** Docket would have to know which branch to read, so the name lives locally either way. Reading docket.toml from that branch adds nothing except a way for the answer to change.
2. **Builds could retarget themselves.** Build PRs merge into the work branch, so a merged PR could edit `work_branch` on staging and point docket at production. docket-dpw put the setting on the default branch for exactly this reason: a build can't retarget its own PR.
3. **The registration is protected for free.** It is an owner command (`--owner`) and a store under the git common dir. The guards read `docket guard paths --json` live, so once this docket is installed the new file and command are protected with no hook change. I checked with the built binary in this worktree: `block-file-write.py` refuses a Write to `.git/docket/work-branch` (exit 2), and `docket-owner.py` refuses `echo main > .git/docket/work-branch` (exit 1). With the installed (old) docket both were allowed.

## How `docket branch` resolves now

Without a link (no `code_repo` in docket.toml):

| docket.toml `work_branch` on origin/<default> | Registration | Result |
| --- | --- | --- |
| absent | absent | default branch (unchanged) |
| set | absent | that branch (unchanged) |
| absent | R | R |
| equals R | R | R |
| differs from R, including the default branch | R | **refused**, naming both values and `origin/<default>:docket.toml` |

- **Unreadable registration:** refused. That covers an empty file, more than one line, whitespace, a symlink, or a store directory that is not a real directory.
- **R missing from cached origin:** refused (fail closed). It never falls back to the default branch.

Linked projects keep the old path untouched. They ignore any registration file, and `docket work-branch` refuses on them ("its work_branch stays in docket.toml").

Registration checks:
- It needs `--owner`.
- The name must be plain: not empty, no leading `-`, no whitespace or control characters.
- It must exist as `refs/remotes/origin/<name>`, so `HEAD`, `trunk~0` and branches missing from origin are refused.
- Every worktree of the clone shares it, and it is never committed.

## Evidence

- **TDD at the CLI seam** (`crates/docket-cli/tests/commands.py`): five new tests. I ran them against the old code first: 6 failures, red as expected. Then green: the `-k branch` group ran 14 tests, all OK. Together they cover:
  - production-style default branch without docket.toml
  - registration refused without `--owner`
  - JSON results, and the store file content
  - the same answer from the main checkout, a worktree and a subfolder
  - fail closed after the registered branch's ref is deleted
  - clear goes back to the default branch
  - refusal of bad and unknown names, and the help pages
  - the agree / conflict / conflict-with-default table
  - unreadable stores
  - linked projects
  - `ls` and `check` still read the shared store
- **E2E at the dispatch seam** (`/tmp/docket-a03-probe/probe.py`, output in `output.txt`): a scratch clone where origin's default branch is `production` with no docket.toml, and `staging` has docket.toml. It calls the skills' real `sync-main.py` `project()` and `checkout_base()`; `launch.py` and `closeout.py` use these for the build base, and closeout passes the result to `gh pr create --base`.
  ```
  $ docket branch --json  -> {"work_branch":"production","default_branch":"production"}
  $ docket work-branch staging --owner --json  -> {"work_branch":"staging"}
  $ docket branch --json  -> {"work_branch":"staging","default_branch":"production"}
  sync-main: default=production build base / PR target=staging at bc632007e3c1 (origin/staging bc632007e3c1)
  (staging deleted on origin, fetch --prune)
  $ docket branch --json  -> exit 2: .../.git/docket/work-branch: The work branch "staging" is missing from the cached branches of origin.
  sync-main after staging deleted: refused: (same error)
  ```
- **Final gate**, run from the main checkout under the shared lock: `flock /tmp/claude-1000/s/154433767668/scratchpad/gate.lock timeout 3600 python3 ~/.agents/skills/dispatch/scripts/closeout.py gate docket-a03 --gate 'nice -n 19 env CARGO_BUILD_JOBS=3 RUST_TEST_THREADS=3 scripts/gate.sh'`. Output: `check_gate docket-a03: ok` / `gates feat/docket-a03-work-branch-registration: ok`. `builds/docket-a03/gates.json` records that one gate command at tip `63314e67` with exit 0. That is the whole gate list, at passing HEAD `63314e6729b56ac0bd14f8a0993feb229ed126ec`.

## Review (against e1c831bd, run in this session)

### Standards
- No Critical or Important findings.
- **Minor:** the core reuses the shared `owner()` refusal text ("live steering"). The CLI checks `--owner` first with its own message, so users never see it. Left as is.
- There is no state machine: this is a pure resolution table. No `#[allow]` or expectations were added, and the gate passes.

### Spec
- **Done:** registration before any docket.toml exists on the default branch; `docket branch` prints staging; builds start from staging and PRs target it (E2E above); fail closed when the branch is missing; linked projects and default-is-work projects unchanged (existing tests pass untouched).
- **"The merge rules":** today they do not read the work branch for unlinked projects. The target and recording checks are linked-only, and docket-nu9 extends them. I made no merge-rule change. nu9 should take its target from `Repository::branches` so it sees the registration.

### Risk and security
- **Can a path resolve to the default branch once a different branch is registered?** No:
  - an unreadable registration errors; it is never read as "absent"
  - a committed value that differs, including the default branch, is a refusal
  - a registered branch missing from origin is refused by the existing check
- **Window:** it reads only `code_link().branch`, which is linked-only, so it is unaffected.
- **Wire and inventory changes:**
  - `docket guard paths --json` now lists `docket/work-branch` in `git_common` and `work-branch` in `owner_commands`. I updated the pinned test in `crates/docket-cli/tests/guard.rs`. Per `docs/guard-facts.md`, this needs a guard review.
  - Root help: the `branch` line became `branch, work-branch`; the fixture is updated.
  - `skill.txt` tells agents never to change the registration.
- **Concurrency:** the write uses the same write lock and common-store lock as `build-limit`, and publishes by atomic rename.
- **Freshness:** as with docket-dpw, the answer is only as fresh as the last fetch.

## Discovered work (not filed)
1. `~/dev/dotfiles/agents/claude-hooks/docket-owner.py` `MINIMUM` (used when the inventory query fails) lacks `docket/work-branch` and the `work-branch` owner command. Add them, plus tests in `test_docket_owner.py`. Until then, a failed query leaves the file protected only by the scratch and owner-flag rules.
2. Guard review of the inventory change, as above.
3. `sync-main.py` `checkout_base` requires the main checkout to sit on the default branch. For a production/staging project that means the main checkout is on production, which has no docket.toml or tickets yet. `docket branch` works there (it only needs Git), but ticket commands in that checkout will not until tickets reach production. This is a skills/onboarding question for the requesting project.
4. docket-nu9 should resolve its target via `Repository::branches` (above).

## Not verified
- I did not run `verify-merge`: I made no change to merge policy, receipts or question transitions.
- I did not install this binary or test the window.

## Child sessions
None started; no terminals to remove.
