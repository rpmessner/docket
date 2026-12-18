# docket-v2x · Design round only

**Recommend grouped.** When a linked repo has an open release or hotfix PR targeting another branch (often older than feature work targeting `develop`), `grouped` keeps actionable PRs (`1 waiting`) at the top right under the header and places off-target PRs below a muted `Other target branches · N` divider with `"You merge and deploy this one yourself."` and no Approve button. The `Approve records your assent in docket…` help line stays paired with the actionable cards above the rule. `in-place` is simpler and preserves pure chronological order, but forces you to scan past unapprovable PRs at the top of the list.

Throwaway commit `c73dcc7ad12fb1ffdccd0987ce6d31e1eea88e4e` on `design/docket-v2x-target-branch` (rebased/fast-forwarded onto integration tip `7c5c9450d97f17372f8ccf8cbabefc59e30115af`). Do not merge. No product implementation, live windows, or child terminals. Coordinator published `4135223e8a93644242e2066aafee884ecbffab79` and filed `docket-q-159bdbde1e192779`.

## Design pack

Data: skipped — no table, column, or on-disk approval record schema changes (off-target refusal is evaluated live against the PR's `baseRefName` and the link's `work_branch`).

State: skipped for this mockup-only round (static test-only render variants). For the upcoming implementation round, `crates/docket-window/src/pulls/decision.rs` (`docket_fsm::machine!`, at `7c5c9450`) will need an off-target state (or guard before `Event::Approve` and `Event::SendBack`) that refuses `Approve`, excludes off-target PRs from `waiting`, and ignores any earlier approval receipt when `base_ref_name != link.branch`. Formal check: recommended for the merge approval path (`verify-merge` skill — an approved PR whose target changes on the forge must answer "not approved" in both window and `docket pull show`).

Flows: skipped for this mockup-only round (both data and state skipped here).

UI:
- Today (`pulls/view.rs`, `pulls/view/actions.rs` at `7c5c9450`): linked projects show `Code repo ./darkroom · Work branch develop` in the project header, but PR cards omit `base_ref_name` and show an active `Approve on Local` button on every mergeable PR regardless of target branch; `pull_count` counts off-target PRs in `waiting`.
- Both options (`in-place` and `grouped`):
  - Show `head → base` (`release/2.4-presets → main`, `feat/photo-kit-album → develop`) on linked-repo PR cards, with `→ base` `flex_none` so narrow widths never truncate the target branch.
  - Exclude off-target PRs from `waiting` and the Pull requests tab badge (`1 waiting`, badge `1`).
  - Give off-target cards a muted left stripe and muted status pill, remove `Approve on Local` and the disabled `Send back` button, and render the plain muted note `"You merge and deploy this one yourself."`.
  - Unlinked repos do not change.
  - States: empty (`"No open pull requests."`) and loading/refreshing keep existing behavior; if all open PRs are off-target, `0 waiting` appears above the list/section; error/stale listing keeps existing `"Stale · <reason>"` banner.
- UX critique (all visual lenses; brand skipped — no brand files):
  - Visual hierarchy & composition: initial capture had artificial `"Design evidence ready · 2 pictures"` panels pushing PR #11's note below the fold at `658×790` in `grouped`; cleared fixture design reviews so all 12 captures fit cleanly above the fold. `grouped` gives the strongest entry point and Gestalt proximity (actionable card + approval help above the rule; off-target card below `Other target branches · 1`). `in-place` keeps chronological order but puts an unapprovable older PR above the actionable one.
  - Typography, color, density, affordance: uses existing theme tokens (`t.muted`, `t.border`, `t.surface`, `t.colors[1]`); no false affordances (plain muted copy instead of disabled buttons); state is never communicated by color alone (muted stripe/pill + `→ main` + removed CTA + explicit copy).

## Evidence

Folder `~/dev/utils/docket-targetbranch/.pi/design/docket-v2x/`.
Option → published mapping (`4135223e8a93644242e2066aafee884ecbffab79`):
- `today/<change>.png` → `docket-v2x/<change>/current.png`
- `in-place/<change>.png` → `docket-v2x/<change>/in-place.png`
- `grouped/<change>.png` → `docket-v2x/<change>/grouped.png`

Headless whole-window `Request::Shot`, fictional linked project `alpha` (`./darkroom`, `work_branch = develop`, `silverleaf/darkroom` on GitHub), with PR #11 (`release/2.4-presets` → `main`, 4d, Mergeable) and PR #12 (`feat/photo-kit-album` → `develop`, 1d, Mergeable). 12 pictures total.

### today (published as `current`) · Current behavior

dark-658 — Both #11 (to main) and #12 (to develop) show Approve on Local; target branch hidden; 2 waiting.
Image: https://github.com/rpmessner/docket/blob/4135223e8a93644242e2066aafee884ecbffab79/docket-v2x/dark-658/current.png?raw=true
light-658 — Light narrow view; both PRs look identically approvable.
Image: https://github.com/rpmessner/docket/blob/4135223e8a93644242e2066aafee884ecbffab79/docket-v2x/light-658/current.png?raw=true
dark-1198 — Dark split desk; header says Work branch develop, yet #11 to main offers Approve on Local.
Image: https://github.com/rpmessner/docket/blob/4135223e8a93644242e2066aafee884ecbffab79/docket-v2x/dark-1198/current.png?raw=true
light-1198 — Light split desk baseline.
Image: https://github.com/rpmessner/docket/blob/4135223e8a93644242e2066aafee884ecbffab79/docket-v2x/light-1198/current.png?raw=true

### in-place · Off-target card keeps its place, Approve replaced by plain note

dark-658 — #11 stays first by age with muted stripe, `→ main`, no Approve, and "You merge and deploy this one yourself."; 1 waiting.
Image: https://github.com/rpmessner/docket/blob/4135223e8a93644242e2066aafee884ecbffab79/docket-v2x/dark-658/in-place.png?raw=true
light-658 — Light narrow view of in-place option.
Image: https://github.com/rpmessner/docket/blob/4135223e8a93644242e2066aafee884ecbffab79/docket-v2x/light-658/in-place.png?raw=true
dark-1198 — Dark split desk; #11 stays in place above #12 without Approve.
Image: https://github.com/rpmessner/docket/blob/4135223e8a93644242e2066aafee884ecbffab79/docket-v2x/dark-1198/in-place.png?raw=true
light-1198 — Light split desk of in-place option.
Image: https://github.com/rpmessner/docket/blob/4135223e8a93644242e2066aafee884ecbffab79/docket-v2x/light-1198/in-place.png?raw=true

### grouped · Off-target PRs grouped under a separate muted heading (recommended)

dark-658 — Actionable #12 (`→ develop`, Approve on Local) sits first under 1 waiting; #11 (`→ main`) sits below muted `Other target branches · 1` with "You merge and deploy this one yourself.".
Image: https://github.com/rpmessner/docket/blob/4135223e8a93644242e2066aafee884ecbffab79/docket-v2x/dark-658/grouped.png?raw=true
light-658 — Light narrow view of grouped option.
Image: https://github.com/rpmessner/docket/blob/4135223e8a93644242e2066aafee884ecbffab79/docket-v2x/light-658/grouped.png?raw=true
dark-1198 — Dark split desk; actionable PR and approval help above the rule, off-target PR below.
Image: https://github.com/rpmessner/docket/blob/4135223e8a93644242e2066aafee884ecbffab79/docket-v2x/dark-1198/grouped.png?raw=true
light-1198 — Light split desk of grouped option.
Image: https://github.com/rpmessner/docket/blob/4135223e8a93644242e2066aafee884ecbffab79/docket-v2x/light-1198/grouped.png?raw=true

## Implementation plan after selection

1. **Window decision & approval state (`docket-window/src/pulls/`)**: add target-branch eligibility for linked repos (`link.branch == p.base_ref_name`). Extend `pulls/decision.rs` (or pass eligibility into `Pull::decision` / `waiting` / `Shell::approve`) so off-target PRs never enter `Approved` (even if an earlier receipt exists for the same head), refuse `Approve`, exclude themselves from `waiting` and notifications, and render the chosen layout (`grouped` or `in-place`) in both the project list, expanded card view, and combined All-projects list. Unlinked repos stay unchanged.
2. **Merge approval check (`docket-cli/src/pull.rs`)**: extend the live `gh pr view --json url,state,headRefOid,baseRefName` query and check the resolved checkout's `Repository::code_link`. If linked and `live.base_ref_name != link.branch`, return a non-approved verdict (even if a valid approval receipt exists for `head_ref_oid`), so `docket pull show URL --json` answers `approved: false`.
3. **Tests & `verify-merge`**: add separate unit/integration tests for window refusal (including an already-approved PR whose `baseRefName` changes on the forge) and CLI `docket pull show` refusal, plus unlinked-repo parity. Run the `verify-merge` skill and full `scripts/gate.sh`.

## Review notes

Compared `7c5c9450d97f17372f8ccf8cbabefc59e30115af...c73dcc7ad12fb1ffdccd0987ce6d31e1eea88e4e` in session (no subagents).

- **Standards**: no open findings. All mockup toggles are `#[cfg(test)]` with an RAII thread-local reset guard; non-test builds compile trivial `false` stubs. No `#[allow]`, no `#[expect]`, no boundary violations. `cargo fmt -p docket-window --check` and `git diff --check` clean.
- **Spec**: no open mockup gaps. Today + both required options (`in-place`, `grouped`) captured in whole-window `Request::Shot` at 658 and 1198, dark and light (12/16 budget), with the exact owner copy `"You merge and deploy this one yourself."`. Real approval refusal in window and `docket pull show`, expanded card / All-projects handling, and `verify-merge` are deferred to the build round.
- **Risk**: no persistence, wire format, public API, shared config, or concurrency changes. Existing `linked_header` and `project_and_combined_order` pass unchanged. Discard throwaway commit after owner pick.

## Final checks

- Passing HEAD: `c73dcc7ad12fb1ffdccd0987ce6d31e1eea88e4e`
- Recorded via `closeout.py gate docket-v2x` (`check_gate docket-v2x: ok`, `gates design/docket-v2x-target-branch: ok`) with exact commands:
  1. `/usr/sbin/mise exec -- cargo fmt -p docket-window --check`
  2. `git diff --check`
  3. `CARGO_BUILD_JOBS=4 RUST_TEST_THREADS=1 nice -n 19 /usr/sbin/mise exec -- cargo test -j4 --locked -p docket-window --lib capture_target_branch`
  4. `CARGO_BUILD_JOBS=4 RUST_TEST_THREADS=1 nice -n 19 /usr/sbin/mise exec -- cargo test -j4 --locked -p docket-window --lib linked_header`
  5. `CARGO_BUILD_JOBS=4 RUST_TEST_THREADS=1 nice -n 19 /usr/sbin/mise exec -- cargo test -j4 --locked -p docket-window --lib project_and_combined_order`
- Verified all 12 local PNGs under `.pi/design/docket-v2x/` are 12/12 byte-identical to published Git blobs at `4135223e8a93644242e2066aafee884ecbffab79` and visually inspected all 12 captures.
- Main checkout `docket check`: `valid: true`, `errors: []` (four unrelated `claimed, nothing running` warnings).
- Clean worktree, no scratch windows or child terminals started. No full product gate or Try it for this design-only round.
