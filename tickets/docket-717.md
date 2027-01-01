---
id: docket-717
title: "Never block Approve on missing design evidence; keep it advisory"
type: bug
status: closed
priority: 1
parent: null
blocked_by: []
related: []
supersedes: []
discovered_from: null
labels: ["design"]
created: 2026-12-31
closed: 2026-12-31
close_reason: "PR #746 at 829185334f5583874195c955d31a8bde94dfd497. Review desk and phone inbox keep exact-head approval available with design gaps; conflicts, failed checks, changed inputs, and receipt policy stay unchanged. Native 658 px and 1198 px fixtures and the phone inbox receipt test passed. Before and after evidence is in the PR. The unmodified supplemental cross-guard verifier reports a pre-existing retired-v2 receipt expectation mismatch; the CLI still refuses that fixture, as on base. Run the required project checks before requesting Approve."
---

## For you
The Approve button stays available on pull requests even when Docket's automated design-evidence checklist thinks a `Before` capture or table row is missing. The checklist can still show as advisory info, without blocking you from approving a PR you have already reviewed.

## Why now
Owner, 2026-12-31 (on PR #741 for `docket-uba.17.5`): "stop holding up prs w/ 'design evidence not ready' especially when the PR is festooned w/ screenshots". Docket hid the Approve button behind "Design evidence is missing" (`missing Before` on two new UI elements) and offered only `Send back`, blocking merge on a PR the owner wanted to approve.

## Touches
- `crates/docket-core/src/owner_ops/pull.rs`: stop rejecting owner approval when `design_evidence` reports gaps (`!review.gaps.is_empty()`) or missing pictures.
- `crates/docket-window/src/pulls/view/actions.rs` (and `crates/docket-window/src/pulls/design.rs`): keep `Approve` enabled when only design-evidence gaps exist; show any missing-evidence note as advisory only, not a hard blocker replacing `Approve` with `Send back`.
- `crates/docket-cli/src/inbox/data/pulls.rs`: allow CLI/phone inbox approval without failing on design-evidence gaps.
- Update related tests (`crates/docket-window/src/input_tests/wake/marked_pull.rs`, `crates/docket-window/src/pulls/tests/buttons.rs`, `crates/docket-core/src/design_review/tests.rs`).

## Leaves alone
- Merge conflicts and failing checks (those still warn/block as before).
- Rendering screenshots and the design-evidence summary card itself (stays visible as advisory info).

## How to check
- `scripts/gate.sh` passes.
- On a marked PR with missing `Before` captures (like PR #741), the Review desk still shows the advisory note, and `Approve` is present, clickable, and records approval.

## Risk or cost
Low; removes a false-positive gate that blocked the owner from approving their own reviewed PRs.

## Visual change
Yes
