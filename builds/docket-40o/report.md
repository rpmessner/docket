# docket-40o report: read recorded pulls from the work branch, not the main checkout's HEAD

Branch `fix/docket-40o-records-from-work-branch`. HEAD `e85fc933`. Not pushed. No child sessions started; no terminals to remove.

## Summary

For an unlinked project whose work branch is not its default, `Recorded::load` now reads `recorded-pulls.txt` from `refs/heads/<work branch>`, not the main checkout's `HEAD`. A record committed on the work branch stays visible whatever branch the main checkout is on.

- Linked projects and projects whose work branch is the default read `HEAD` as before.
- Writing is unchanged: `record_pull` still commits only while the main checkout is on the work branch.
- A missing local work-branch ref has no committed records. Build-branch matching still applies. There is no fallback to `HEAD`. (Coordinator decision A.)
- An unresolved work branch fails closed (`WorkBranchUnresolved`).

## Commits

- `94f2306a` fix(docket-40o): read recorded pulls from the work branch ref
- `3cc40108` merge of `origin/feat/docket-dnc.37.3-split-desk` (coordinator request, tip `a68ab306`)
- `c8dff105` fix(docket-40o): missing work-branch ref has no committed records; name the branch
- `c6c2a7e6` refactor(docket-40o): explicit verdict checks for the unrecorded detail (clippy `wildcard_enum_match_arm` in the gate)
- `e85fc933` merge of `origin/feat/docket-dnc.37.3-split-desk` (coordinator request, tip `5cf1ebd3`)

## What changed

- `crates/docket-core/src/pull/recorded.rs`
  - New `record_revision`: `HEAD` for linked and default-work-branch projects; `refs/heads/<branch>` for other unlinked work branches (`None` if the ref is missing); `WorkBranchUnresolved` if unresolved.
  - `read_committed_bytes` takes the revision. `record_pull` still reads `HEAD`.
- `crates/docket-cli/src/pull.rs`: for an unlinked work-branch project, an `unrecorded` result adds the detail `Recorded pulls are read from work branch "<branch>".` Linked output is unchanged.
- `crates/docket-core/tests/linked_merge.rs`
  - Work-branch fixtures now commit records on a real `develop` ref while the main checkout stays on `main`. `init` uses `-b main`.
  - New test `work_branch_records_are_read_from_the_work_branch_not_the_checkout`: approves with the record on develop and main checked out; a missing ref refuses as `Unrecorded`.
  - The 10,080-state sweep is unchanged: 386 approve.
- `crates/docket-cli/tests/receipt.rs`
  - `record_on_work_branch_stays_visible_when_main_checkout_moves_off_it` (the bug).
  - `missing_work_branch_ref_refuses_recorded_url_and_keeps_build_branches`: a recorded-only URL is refused as `unrecorded` and the text names `"develop"`; a build branch still approves.
- `.agents/skills/verify-merge/verify-merge.py`: new receipt case `work-record-elsewhere` (record on develop, main on default → `owner_approved`).
- `.agents/skills/verify-merge/SKILL.md` and `README.md`: where records are read from.

## Evidence

- Focused tests, final code:
  - `cargo test -p docket-core --test linked_merge`: 7 passed; `linked-model 10080 386`.
  - `cargo test -p docket-cli --no-default-features --test receipt`: 21 passed.
- verify-merge, at `c6c2a7e6` (before the no-op refactor `e85fc933` merged in; the gate covers that):
  - `linked model: 10080 states (386 approve), 0 mismatches`
  - `docket: 52 receipt cases, 0 mismatches`
  - Python, shell and Pi: switched
  - `441 file sets (3 approve, 202 invalid), 137 command checks (0 conservative denials); 0 discrepancies`
  - Exit 0. Saved to `builds/docket-40o/evidence/verify-merge.txt`.
- Deliberate weakening (read `HEAD` for unlinked work branches):
  - `receipt::record_on_work_branch_stays_visible_when_main_checkout_moves_off_it` fails.
  - The verify-merge receipt-step run fails at that test, as the skill predicts.
  - A scratch copy of the script with the model and receipt cargo steps skipped, run under the weakening, fails `work-record-elsewhere`: `expected owner_approved ... got unrecorded`. Saved to `builds/docket-40o/evidence/verify-merge-weakened.txt`. The scratch script was removed.
  - The weakening is reverted; `crates/` matched HEAD before the commit.
  - Note: my first weakening edited the wrong match arm and was a no-op. The receipt test still passed, which exposed it. The real weakening is in the first arm.
- Final gate (under `gate.lock`, from the main checkout, `closeout.py gate docket-40o`): `check_gate docket-40o: ok`, `gates fix/docket-40o-records-from-work-branch: ok`. Exit 0 at `e85fc933`.
- Gate record (`builds/docket-40o/gates.json`): base `5cf1ebd3`, tip `e85fc933`; gate command `nice -n 19 env CARGO_BUILD_JOBS=3 RUST_TEST_THREADS=3 scripts/gate.sh`, exit 0.

## Review notes

Scope: `git diff eef7354c..HEAD`, plus the coordinator's two merges.

### Standards
- Fixed (gate): the clippy wildcard in `pull.rs` (`c6c2a7e6`). No `#[allow]` or expectations added.
- Fixed in-place: the `Recorded::load` rustdoc now describes the ref read and the missing-ref case.
- Open, minor: the detail text for a missing ref says only "Recorded pulls are read from work branch X". It does not say the ref is missing. That follows the coordinator's direction (names the branch). Refine only if asked.

### Spec
- Done: records read from the work branch ref; linked and default-branch projects unchanged; no `HEAD` fallback; unresolved fails closed; writing unchanged; receipt case and weakening added.
- Done: the existing `work_branch_project_approves_only_recorded_pulls_into_it` still passes.

### Risk
- Persistence and wire: no new file formats. `docket pull show --json` reason values unchanged; the detail is text only.
- Cost: `Recorded::load` now calls `Rules::resolve` (a few `git` calls) before reading. Linked path cost is unchanged in kind; the window already resolves rules once per listing.
- Concurrency: `record_pull` still checks the branch inside the write lock. Reads of `refs/heads/<branch>` are not locked against a concurrent `git update-ref`; a read sees either the old or new commit.

## Open / not done
- Not advanced: the verify-merge Sync line in `SKILL.md` (nu9 finding 2). I did not check correspondence against the intervening hook and guard commits.
- Discovered work, for the coordinator to file (not created here): build-branch recognition still needs `tickets/` on disk in the main checkout (nu9 finding 1, a03 item 3). This change does not address it.
- Not verified: no live window or preview. Nothing user-facing changed beyond the one-line text detail.

## Try it
None. No user-facing change beyond the `docket pull show` text detail; no preview, walkthrough or recording.
