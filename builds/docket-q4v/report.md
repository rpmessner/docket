# Report: docket-q4v

Branch `feat/docket-q4v-merge-model` in `~/dev/utils/docket-mergemodel`, merged cleanly through `origin/feat/docket-dnc.37.3-split-desk` (`41af53d4dc3314d3ba7587cb779dde485ad83262`, PRs #357 and #358). Passing HEAD: `254a4171f4567988ff01c80c83efaddcc54af457`.

## What changed

1. **Rule 5 enforcement in `docket` (owner decision `docket-q-863bddd9aa373edf`, `B-split`) — linked repos only; unlinked repos unchanged:**
   - `crates/docket-core/src/pull/receipt.rs`: added `Verdict::{ChecksMissing, ChecksPending, ChecksFailed, BaseBehind}`, `CheckRollup`, `CheckStatus`, `BaseFreshness`, `LiveCheck`, `evaluate_checks` (requires non-empty `statusCheckRollup` where every `CheckRun` is `COMPLETED`/`SUCCESS` and every `StatusContext` is `SUCCESS`; empty/null refuses `ChecksMissing`, pending/in-progress refuses `ChecksPending`, failing/skipped/neutral/unknown refuses `ChecksFailed`), and `evaluate_base_comparison` (requires valid 40-hex SHAs, `ahead|identical`, `behind_by == 0`, and `merge_base_sha == base_sha`; `behind|diverged` with `behind_by > 0` refuses `BaseBehind`; inconsistent/invalid payloads fail closed as `Unavailable`).
   - `crates/docket-core/src/pull/receipt/store.rs`: added `Store::{is_linked, target_branch, slug, allows_freshness}` and updated `Store::{approved_at_pull, check_pull}` to require `allows_freshness(live)` for linked checkouts while leaving unlinked checkouts unchanged (`allows_freshness` returns `Ok(())`). `Store::provenance_pull` (used by `remote/pulls.rs` for display snapshots) keeps its existing contract.
   - `crates/docket-core/src/forge.rs`: added `compare_endpoint` (percent-encoding non-unreserved bytes in branch names, notably `/` → `%2F`, and rejecting invalid slugs/branches/heads) and `compare_command` (`gh api repos/<slug>/compare/<branch>...<head> --hostname github.com --jq {status,behind_by,base_sha:.base_commit.sha,merge_base_sha:.merge_base_commit.sha}`) so all host protocol details stay inside `docket-core::forge`.
   - `crates/docket-cli/src/pull.rs`: for linked repos, `docket pull show <url> --json` requests `statusCheckRollup` in `gh pr view` (with a 512 KiB response buffer) and queries `forge::compare_command` fresh at call time to verify the PR head contains the latest `origin/<work_branch>` tip; known Rule 5 refusals exit 0 with `approved: false`, `approved_at: null`, and exact 6-key v1 schema (`checks_missing`, `checks_pending`, `checks_failed`, `base_behind`), while lookup/malformed failures exit 1 (`unavailable`). Unlinked repos keep the exact 5-field `gh pr view` call and perform no compare call. No edits were made to `dotfiles` or `skills`.
2. **Executable 5-rule formal model (`crates/docket-core/tests/linked_merge.rs`):**
   - `lifecycle` (`docket_fsm::machine!`): 7 states (`Unrecorded`, `Stacked`, `OtherTarget`, `Eligible`, `ApprovedStale`, `ReadyToMerge`, `Merged`) × 15 events, verifying every `(State, Event)` row, `PublishReceipt` firing only on `(Eligible, Approve)`, `PinnedMerge` firing only on `(ReadyToMerge, MergePinned)`, reachability invariants for all 5 rules, and `mermaid()` export.
   - `store_model`: exhaustively exercises the real `Store::check_pull` and `Store::approved_at_pull` over all 4,032 combinations of `(RepoKind, Recording, Target, ReceiptState, CheckStatus, BaseFreshness)` (338 allow: 2 linked, 336 unlinked; 3,694 deny), plus boundary controls (uncommitted `docket.toml` edit, symlinked ticket, symlinked committed `recorded-pulls.txt`, broken `code_repo`, and end-to-end record → stacked → retarget → Rule 5 → head move progression).
3. **Extended `verify-merge` harness and skill docs (`.agents/skills/verify-merge/{verify-merge.py,test_verify_merge.py,SKILL.md}`):**
   - Runs `linked_merge` and asserts the exact `linked-model 4032 338` summary (unit-tested in `test_verify_merge.py`).
   - Expands `receipt_cases` from 18 to 41 cases covering all 5 linked rules (exact head/stale/missing/closed/not_owner/not_window/watch, off-target/uncommitted-target/broken-link, unrecorded/missing-ticket/uncommitted-recorded/420-vs-42-other-url/recorded/malformed/symlink, stacked/recorded-stacked, checks-missing/null/pending/failed/skipped, base-behind, compare-error, compare-inconsistent) and unlinked parity (`current`, `unlinked-other-target`), plus pin-variant checks on both `current` and `linked-on-target`.
   - Adds `linked_transitions`: exercises `gh pr merge` (URL and bare PR number) from inside the linked `code` checkout (`cwd = <repo>/code`), linked racing push, linked racing retarget (`main` and parent branch), live Rule 5 check invalidation (`[]`, `IN_PROGRESS`, `FAILURE`) and work-branch advance (`base_behind`), and stacked-to-`develop` parent-merge transition across Python (`merge-approval.py`), shell (`block-dangerous-shell.sh`), and Pi (`house-guard/index.ts`).
   - Updates `.agents/skills/verify-merge/SKILL.md` with all 5 rules, bounds, per-rule weakening checklist, and synced commit hashes (`docket 0ffa5fec4dc052ba43b1e22c10448a55fb41d89d`, `hooks a89237c27793f1c8417608f82f68846a6ef2e449`, `guard 4f8724c8b33551a6ec74d45a51ca65ed79dd0a66`).

## Evidence

### TDD RED → GREEN
- **Slice 1 (`docket-core` evaluators & `compare_endpoint`):** wrote `evaluate_checks_requires_non_empty_all_success`, `evaluate_base_comparison_requires_latest_work_branch_ancestry`, and `compare_endpoint_encodes_work_branch_and_rejects_invalid_inputs` in `crates/docket-core/tests/receipt.rs` against stub implementations; verified all 3 failed on their assertions (`Missing` vs `Passed`, `Behind` vs `ContainsLatest`, `Some(...)` vs `None`); implemented real logic → all 11/11 `docket-core --test receipt` tests passed.
- **Slice 2 (`docket-cli` `docket pull show`):** wrote `linked_repo_requires_passing_checks_and_latest_work_branch` in `crates/docket-cli/tests/receipt.rs`; verified RED failure before updating `crates/docket-cli/src/pull.rs`; implemented live `statusCheckRollup` + `forge::compare_command` lookup → all 17/17 `docket-cli --test receipt` tests passed.
- **Live GitHub API check:** verified `gh api "repos/rpmessner/docket/compare/feat%2Fdocket-dnc.37.3-split-desk...41af53d4"` (`identical`, `behind_by: 0`) and `...1d894a5d` (`behind`, `behind_by: 20`) with `--hostname github.com --jq '{status,behind_by,base_sha:.base_commit.sha,merge_base_sha:.merge_base_commit.sha}'`.

### Deliberate weakening checks (every rule caught, all scratch edits reverted)
Each weakening was applied individually to a clean tree, tested with `verify-merge.py`, confirmed to fail (exit 1) for the targeted rule, and reverted before the next:
1. **Rule 1 (exact commit):** accepted stale receipt in `Store::provenance` → `verify-merge.py` exited 1 (`tracked_overlap_does_not_fall_back_to_watch_or_stale_history` failed on `!verdict.approved`).
2. **Rule 2 (permitted target):** returned `true` from `Store::allows_target` → `verify-merge.py` exited 1 (`linked_repo_only_approves_its_work_branch` and `linked_repo_requires_recorded_pull_or_build_branch` failed).
3. **Rule 3 (recorded pull requests):** returned `Ok(true)` from `Store::is_recorded` → `verify-merge.py` exited 1 (`linked_repo_requires_recorded_pull_or_build_branch` failed).
4. **Rule 4 (stacked waits for parent):** allowed `recorded.recognizes_target(base_ref_name)` in `Store::allows_pull` while keeping plain off-target (`main`) refused → `verify-merge.py` exited 1 (`linked_repo_only_approves_its_work_branch` still passed while `linked_repo_requires_recorded_pull_or_build_branch` failed), and `cargo test -p docket-core --test linked_merge` independently failed on `(Linked, BuildExistingTicket, ParentBuild, ExactHead, Passing) -> OwnerApproved != WrongTarget`.
5. **Rule 5a (passing GitHub checks):** returned `CheckStatus::Passed` on empty `checks.is_empty()` → `verify-merge.py` exited 1 (`linked_repo_requires_passing_checks_and_latest_work_branch` failed).
6. **Rule 5b (latest work branch tip):** allowed `BaseFreshness::Behind => Ok(())` in `Store::allows_freshness` → `verify-merge.py` exited 1 (`linked_repo_requires_passing_checks_and_latest_work_branch` failed).
7. **Legacy exact evidence (`SKILL.md` step 3):** replaced `item == pull_request` with `item.starts_with(pull_request)` in `Question::accepted_pull` → `verify-merge.py` exited 1 (`question::tests::approval::merge_approval_closure` failed on `pull/42` matching `pull/420`).

### Final `verify-merge` at HEAD `254a4171f4567988ff01c80c83efaddcc54af457`
- `timeout 600 python3 -B -m unittest discover -s .agents/skills/verify-merge`: `Ran 3 tests ... OK`.
- `timeout 600 nice -n 19 env CARGO_BUILD_JOBS=3 RUST_TEST_THREADS=3 /usr/sbin/mise exec -- python3 .agents/skills/verify-merge/verify-merge.py "$HOME/dev/dotfiles/agents/claude-hooks" "$HOME/dev/utils/skills/pi/house-guard/index.ts"`: exited 0:
  - `question::tests`: 21 passed
  - `docket-cli --test receipt`: 17 passed; `docket-core --test receipt`: 11 passed
  - `linked model: 4032 states (338 approve), 0 mismatches`
  - `docket: 41 receipt cases, 0 mismatches`
  - `Python: switched`, `shell: switched`, `Pi: switched`
  - `racing push: simulated server rejected old pin; guards refused both retries`
  - `linked transitions: code cwd, racing push, racing retarget, live checks/base and stacked parent-merge verified`
  - `441 file sets (3 approve, 202 invalid), 137 command checks (0 conservative denials); 0 discrepancies`

## Review findings

Self-reviewed the full diff `origin/feat/docket-dnc.37.3-split-desk...HEAD` sequentially across Standards, Spec, and Risk without subagents.

- **Standards:**
  - *Fixed:* First workspace gate caught `"github.com"` in `crates/docket-cli/src/pull.rs` via `host_protocol_stays_in_forge`; moved `compare_command` into `crates/docket-core/src/forge.rs` (`0ffa5fec`). Also split three >100-line test functions so `clippy::too_many_lines` passed with zero `#[allow]` or `#[expect]` attributes.
  - *Open:* Minor: `crates/docket-cli/src/pull.rs` calls `store.provenance_pull` once to gate the network `compare` call and then `store.approved_at_pull` re-reads local receipts; deterministic and fail-closed, left as-is to keep `approved_at_pull` the single authoritative seam.
- **Spec:**
  - *Checked:* All 5 linked-repo rules and unlinked parity match `docket-q4v` and owner decision `docket-q-863bddd9aa373edf` (`B-split`). Nothing user-visible changed; `dotfiles` and `skills` were not edited.
  - *Open:* None.
- **Risk (Blast Radius):**
  - *Checked:* `docket pull show <url> --json` preserves the exact 6-key v1 response contract, so installed `dotfiles` `merge-approval.py` and Pi `house-guard` enforce all 5 rules with zero hook edits (proven by `verify-merge.py`). `Store::approved_at_pull` and `Store::check_pull` gained `live: LiveCheck`; all workspace callers updated; `remote/pulls.rs` continues using `Store::provenance_pull`. `gh pr view` buffer raised to 512 KiB for large check rollups; `gh api compare` uses `--jq` to stay ~150 bytes and percent-encodes branch slashes.
  - *Open / Boundary:* GitHub enforces `--match-head-commit` atomically at merge time; base retargets, check status changes, or work-branch pushes occurring between `docket pull show` and GitHub's merge execution are outside server-enforced atomicity (documented in `.agents/skills/verify-merge/SKILL.md`).

## Remaining work / Not verified

- macOS test run and verification against a live linked GitHub repository on `work_mac`.
- Companion `skills` merge work (`sk-18v`) remains separate in the `skills` repo.
- Side observation (out of scope for `docket-q4v`): `recorded-pulls.txt` is not listed in `docket guard paths --json` (`checkout`); `Recorded::load` reads only committed `HEAD:recorded-pulls.txt`.
- No scratch windows or child Herdr terminals were started. Branch was not pushed.

## Commits and final gate

Branch: `feat/docket-q4v-merge-model`
Passing HEAD: `254a4171f4567988ff01c80c83efaddcc54af457`

- `6caa4c6f` `test(verify-merge): add linked-repo merge model and corpus for rules 1-4 (docket-q4v)`
- `aa413f8c` `Merge remote-tracking branch 'origin/feat/docket-dnc.37.3-split-desk' into feat/docket-q4v-merge-model` (`41af53d4`)
- `dc9e5ebe` `feat(pull): enforce live checks and latest work branch in linked repos and verify-merge (docket-q4v)`
- `15031aa4` `docs(verify-merge): advance docket sync hash after 5-rule verification (docket-q4v)`
- `0ffa5fec` `refactor(forge): keep github compare command inside docket-core::forge (docket-q4v)`
- `254a4171` `docs(verify-merge): sync docket commit after forge refactor (docket-q4v)`

Exact recorded gate command (run from `~/dev/utils/docket`):
```sh
flock /tmp/claude-1000/s/154433767668/scratchpad/gate.lock timeout 3600 python3 ~/.agents/skills/dispatch/scripts/closeout.py gate docket-q4v --gate 'nice -n 19 env CARGO_BUILD_JOBS=3 RUST_TEST_THREADS=3 scripts/gate.sh'
```
Output:
- `check_gate docket-q4v: ok`
- `gates feat/docket-q4v-merge-model: ok`
- Receipt saved at `~/dev/utils/docket/builds/docket-q4v/gates.json` (`base: 41af53d4dc3314d3ba7587cb779dde485ad83262`, `tip: 254a4171f4567988ff01c80c83efaddcc54af457`, `exit: 0`).
- Working tree clean (`git status`, `git diff --check`).
