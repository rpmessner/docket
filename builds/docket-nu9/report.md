# docket-nu9 report: work-branch merge rules for any project whose work branch is not its default

Branch `feat/docket-nu9-work-branch-rules`. HEAD `e36e309eb6e7e7f600673eb89f47cf7abebe04e9`. Not pushed.

Commits on top of `cb517707`:
- `d551ee4a` feat(docket-nu9): apply work-branch merge rules wherever the work branch is not the default
- `eaf093fc` feat(docket-nu9): window applies the work-branch rules to pull request cards
- `370d83eb` test(docket-nu9): verify-merge covers work-branch projects
- `f9cbe1f7` docs(docket-nu9): merge rules for projects with a separate work branch
- `e36e309e` refactor(docket-nu9): resolve the rules once per remote pull listing

## What changed

- **Core: `docket_core::pull::rules::Rules`** (new) decides which rules apply to a checkout:
  - `Open`: the work branch is the default branch. This is today's unlinked behaviour.
  - `WorkBranch { branch, linked }`: only recorded pull requests into `branch` are approved. Only `linked` adds Rule 5.
  - `Unresolved(reason)`: every approval is refused.
  - Linked projects still read their branch from `code_link`, exactly as before.
  - Other projects resolve through `Repository::branches`, so a03's local `docket work-branch` registration counts.
- **`receipt::Store`** now holds the rules instead of `target_branch`:
  - Linked rules are still read eagerly. Other projects resolve lazily, once per store.
  - Rules 2–4 (target, recording, stacked) apply to any `WorkBranch` project.
  - Rule 5 (`allows_freshness`) stays linked-only. I found no reason to extend it.
  - An unresolved work branch returns the new `Verdict::WorkBranchUnresolved`. In JSON that is `"reason":"work_branch_unresolved"`, with exit 0 like the other known refusals.
- **`Recorded::load`**: an unlinked project takes its ticket prefix from its own `docket.toml`/registry. Linked projects still take it from the link.
- **`record_pull`** now also works for unlinked work-branch projects:
  - It commits `recorded-pulls.txt` only while the main checkout's HEAD is the resolved work branch. The check runs inside the write lock.
  - Otherwise it refuses with `On "main", not work branch "develop".` (or `On a detached HEAD, …`) and commits nothing.
  - Projects whose work branch is the default branch, and unresolved projects, are refused.
  - **Where a record lands for linked projects today (unchanged):** in the ticket repo's main checkout. It is a local `git commit --only recorded-pulls.txt` onto whatever branch that checkout's HEAD is on, with no branch check. Reads come from that checkout's `HEAD:recorded-pulls.txt`.
- **`docket pull show`**:
  - Text output: `Not approved: could not resolve the work branch: <reason>`. For a missing cached origin/HEAD the reason ends in `Run git remote set-head origin -a.`
  - The `WrongTarget` text changed from "linked work branch" to "work branch".
  - `Repository::branches`' origin/HEAD error now names that fix, so `docket branch` prints it too.
- **Remote snapshot (`remote/pulls.rs`)**: `WorkBranchUnresolved` maps to `approved: false`. The rules are resolved once per listing.
- **Window**:
  - Each listing read resolves the rules (linked: from the link, as before). Cards in a work-branch project use the existing linked states: Other target branches, Managed on GitHub, Waiting on parent, the `→ base` label, and Record in Docket. This is option A as you answered it.
  - An unresolved work branch keeps the cards as they are today. Approve then shows `Work branch unknown: run docket branch.`, the fallback line you specified, because the longer form truncated at 1158 px. The full error stays in `docket pull show` and `docket branch`.
  - I did not change how the shared error line wraps.
- **Docs**: a README paragraph under Configure, decision 13 in `docs/specs/docket.md`, and the verify-merge `SKILL.md`.

## Evidence

- **TDD at the CLI seam** (`crates/docket-cli/tests/receipt.rs`):
  - `work_branch_project_approves_only_recorded_pulls_into_it`: covers both a docket.toml work branch and a registered one. Approves a build branch into develop. Refuses `wrong_target` into main, including the text line, and refuses `unrecorded` for a deps branch and for a missing ticket.
  - `unresolved_work_branch_refuses_with_the_resolution_error`: without origin/HEAD it gives `work_branch_unresolved` and the text names `git remote set-head origin -a`. A registered `staging` missing from origin gets the same refusal, never the default branch.
  - Red evidence: the existing fixtures failed on the new code until each got a cached origin/HEAD. That is the fail-closed change you OK'd.
- **TDD at the window seam** (`crates/docket-window/src/input_tests/work_branch.rs`). These use the real listing read with a stubbed `gh`, a scratch repo, and develop registered.
  - A pull into main shows "Other target branches (1)" with no Approve. Once retargeted to develop, it approves and writes a receipt.
  - A deps branch shows "Managed on GitHub (1)". Record with main checked out shows `Not recorded. alpha: On "main", not work branch "develop".`; HEAD and main are unchanged and no file is written. On develop, Record commits, the card becomes approvable, and main is untouched.
  - Unresolved (origin/HEAD deleted): Approve shows `Work branch unknown: run docket branch.` and no receipt is written.
  - Screenshots, all at 1158×689:
    - `builds/docket-nu9/evidence/offscreen-fixture-other-target.png`
    - `builds/docket-nu9/evidence/offscreen-fixture-record-refused.png`
    - `builds/docket-nu9/evidence/offscreen-fixture-approve-unresolved.png`
    - All three fit on one line without truncation.
- **Core model** (`crates/docket-core/tests/linked_merge.rs`):
  - `RepoKind` gained `WorkBranch`, `Registered` and `Unresolved`. Unlinked fixtures now cache origin/HEAD. Output: `linked-model 10080 386` (2 linked, 336 unlinked, 24 + 24 work-branch).
  - New boundary tests:
    - A local docket.toml retarget does not count, and failing checks do not refuse.
    - A conflicting registration and a registration missing from origin both give `WorkBranchUnresolved`.
    - Without origin/HEAD, the error names the fix.
    - `work_branch_record_lands_only_on_the_work_branch`: refused on main and on a detached HEAD, accepted on develop, main ref unchanged. This is the refusal test you asked for.
- **verify-merge**, run with the trusted paths `~/dev/dotfiles/agents/claude-hooks` (`af09ecf`) and `~/dev/utils/skills/pi/house-guard/index.ts` (`911f437`), at HEAD `e36e309e`. Exit 0; output in `builds/docket-nu9/evidence/verify-merge.txt`:
  ```
  linked model: 10080 states (386 approve), 0 mismatches
  docket: 51 receipt cases, 0 mismatches
  Python: switched / shell: switched / Pi: switched
  work branch transitions: racing retarget to the default branch refused
  441 file sets (3 approve, 202 invalid), 137 command checks (0 conservative denials); 0 discrepancies
  ```
  - New receipt cases: `work-on-target`, `work-checks-failed`, `work-off-target`, `work-unrecorded`, `work-missing-ticket`, `work-stacked`, `work-registered-on-target`, `work-registered-off-target`, `work-unresolved`, `unlinked-no-origin-head`.
  - The guards refuse every non-approved case on all three paths. The template clone now caches origin/HEAD.
  - The `python3 -B -m unittest discover -s .agents/skills/verify-merge` unit tests pass.
  - I did not advance the Sync line in SKILL.md; the next item explains why.
- **Deliberate weakenings**, one scratch edit at a time, each dropped afterwards; the worktree was clean after each. Each failed both `linked_merge` and its receipt case. The receipt cases ran through a scratch copy of the script that skips the model and `receipt` cargo steps, which otherwise fail first.
  - `Rules::allows_target` accepts any base for an unlinked work branch: fails `linked_merge` and `work-off-target`.
  - `Store::is_recorded` returns `Ok(true)` for an unlinked work branch: fails `linked_merge` and `work-unrecorded`.
  - A `Repository::branches` error resolves to `Open`: fails `linked_merge` and `work-unresolved`.
- **Final gate**, run from the main checkout under the shared lock:
  ```
  flock /tmp/claude-1000/s/154433767668/scratchpad/gate.lock timeout 3600 python3 ~/.agents/skills/dispatch/scripts/closeout.py gate docket-nu9 --gate 'nice -n 19 env CARGO_BUILD_JOBS=3 RUST_TEST_THREADS=3 scripts/gate.sh'
  → check_gate docket-nu9: ok / gates feat/docket-nu9-work-branch-rules: ok
  ```
  `builds/docket-nu9/gates.json` records that one command with exit 0 at tip `e36e309eb6e7e7f600673eb89f47cf7abebe04e9`. That is the complete gate list, and the passing HEAD.

## Review (against cb5177076ce8664ca0167facc1ff37091fd24adc, run in this session)

### Standards
- **Fixed (Important):**
  - `record_pull` exceeded the 100-line lint; I split it into `record_target` and `require_branch`.
  - An unused `Rules::restricted` was dead code; I removed it.
  - Clippy wildcard and `fs::write` issues in the window code; fixed.
  - Two test functions went over the line limit; I moved their fixtures into helpers.
- There is no state machine: `Rules` is a pure resolution, like a03's. No `#[allow]` or expectations were added. `fmt` and `clippy -D warnings` are clean, and the gate passes.
- **Minor, left as is:** the window's `Cache::restricted()` keeps the old call sites (formerly `linked()`), so a03-era linked tests read the same.

### Spec
- **Done:**
  - Separate work branch, from docket.toml or the registration: refused into the default branch and refused when unrecorded, in the window, in `docket pull show` and in all three guard paths (verify-merge).
  - Projects whose work branch is the default branch: unchanged (`Open` path; existing tests pass).
  - The target comes from `Repository::branches`.
  - Rule 5 stays linked-only.
  - Fail closed, with the resolution error in the message.
  - Record commits only on the work branch.
- **Behaviour change you accepted:** an unlinked repo with an origin but no cached origin/HEAD is now refused (`work_branch_unresolved`, "Run git remote set-head origin -a"). Your configured repos with an origin all have origin/HEAD. `wow-addons` has no origin, so it can never match a pull request anyway.

### Risk (wire formats, persistence, concurrency)
- **Wire:**
  - `docket pull show --json` gains one reason value, `work_branch_unresolved`, with the same key set and exit 0. Old and new guards treat any reason other than `owner_approved` as a refusal; verified on Python, shell and Pi.
  - Remote snapshots map it to `approved:false`.
  - The `WrongTarget` and `docket branch` origin/HEAD message texts changed. No fixture pinned either.
- **Persistence:** none new. `recorded-pulls.txt` is only written through the existing path, now behind a branch check.
- **Cost:** an unlinked `Store` runs about five extra `git` calls the first time it needs its rules. The window runs them once per listing read, and remote snapshots once per listing.
- **Concurrency:** the branch check runs inside the main-checkout write lock. A `git checkout` outside docket between the check and the commit is not prevented.

### Open findings (not fixed: they change what gets built)
1. **Important, design:** `Recorded::load` reads `HEAD:recorded-pulls.txt` of the main checkout.
   - For a production/staging project whose main checkout normally sits on production (sync-main requires it), a record committed on staging disappears from view once main is back on production.
   - Build-branch recognition also needs `tickets/` on disk in the main checkout. a03 discovered-work item 3 covers that.
   - Recommendation: read records for unlinked work-branch projects from `refs/heads/<work_branch>:recorded-pulls.txt`. That is a follow-up ticket for you to decide.
2. The verify-merge Sync line (docket `0ffa5fe`, hooks `a89237c`, guard `4f8724c`) is not advanced. Both policies have moved since then (hooks `af09ecf`, guard `911f437`). I checked correspondence only for this change's cases, not the intervening hook and guard changes (`/maintain-formal-verification-skill`).

## Remaining work
None for this ticket. Discovered work for you to file: finding 1, and the Sync-line maintenance in finding 2.

## Not verified
- I did not install the binary and did not open a live window. The window was checked only with offscreen fixtures and screenshots.
- I did not run the paired/remote signed-approve path against a work-branch project. It has no production caller that applies the target rules today.

## Child sessions
None started; there are no terminals to remove.
