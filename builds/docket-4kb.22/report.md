# docket-4kb.22 — footer and Work approvals agree

The same 34 approved tickets produced **7 stalled / 6 Stuck before** and **7 stalled / 7 Stuck after**. The extra row is the idle design. It uses the existing Stuck row with “No mockup round is running.” There is no approval prompt or special box. The tooltip now reads “See Decisions → Work approvals → Stuck.”

Commit `36dccaf8790bacaaa3b771d2c8e4b8450b7dc676` on `fix/docket-4kb.22-stalled-count`. Integration ref `origin/feat/docket-dnc.37.3-split-desk` at `289473d5d06b29f04be24cf1aa9b6b5695aa513b` was already merged. Clean worktree. No publication, live windows, child sessions or scratch terminals.

## Definition and evidence

Kept core `Accounted::problem`: stalled roots and ended, blocked or errored turns count. This keeps coordinator Stop behavior unchanged. Both window callers now use core `problem_with_live`, which applies the existing footer safeguard for running IDs without turn details to that same definition. Work approvals checks it before assigning quiet design rows. All open reviews count as progress; only actionable ones have a link. No change to pickup dispatch, JSON, storage or layout.

The GPUI test observed rendered rows and the footer. For the table, the diagnostic version serialized `board_account` results (`tickets[].accounted.kind` in `docket stalled --json`) on the same fabricated evidence before and after. Every ticket appears in JSON; not every kind counts toward the human total. The only difference in the two traces was the group for `docket-dnc.37.4`. The committed test checks all seven IDs and both counts. A separate CLI integration test runs the actual command and pins the idle-design kind.

| Fixture case (multiplicity if >1) | JSON kind before → after | Footer before → after | Work approvals before → after |
|---|---|---|---|
| Building ×2 | building → building | no → no | In hand → In hand |
| Mockup round running | building → building | no → no | In hand → In hand |
| Design options pending | asked → asked | no → no | Waiting on you → Waiting on you |
| Idle design | stalled → stalled | yes → yes | **In hand → Stuck** |
| Turn ended | turn_ended → turn_ended | yes → yes | Stuck → Stuck |
| Build blocked | build_blocked → build_blocked | yes → yes | Stuck → Stuck |
| Build error | build_error → build_error | yes → yes | Stuck → Stuck |
| Held on ticket | held → held | no → no | In hand → In hand |
| Held on question | asked → asked | no → no | Waiting on you → Waiting on you |
| Held on owner without open step | held → held | no → no | In hand → In hand |
| Owner step open | asked → asked | no → no | Waiting on you → Waiting on you |
| Expired rescope ×2 | stalled → stalled | yes → yes | Stuck → Stuck |
| In review, actionable | in_review → in_review | no → no | Waiting on you → Waiting on you |
| Unclaimed, slot available | stalled → stalled | yes → yes | Stuck → Stuck |
| Waiting for slot | waiting_for_slot → waiting_for_slot | no → no | In hand → In hand |
| Blocked by running ticket ×17 | blocked_by → blocked_by | no → no | In hand (grouped) → In hand (grouped) |

The window pickup wire calls actionable review `waiting_on_you`; core accounts it as `in_review`. Separately, `approved_open_pull_is_in_hand_without_a_review_link` verifies an approved but open PR now shows “In review” in In hand, no link, zero stalled. Previously the ledger discarded non-actionable reviews before accounting, unlike the footer.

## Review against 289473d

- **Standards:** No open findings. This is a pure projection of existing states, not a new lifecycle. State-machine-skeleton: left pickup transitions alone and tested the existing states as a matrix. No lint exceptions or new dependencies.
- **Spec:** Fixed both divergence paths (idle designs and review filtering). Same IDs, counts and tooltip destination tested. No open findings.
- **Risk:** No open blocker. Core `ledger_row` now takes the running-ID set instead of a single boolean so it can check the root too. All workspace callers built. No changes to CLI serialization or Stop criteria. Proof: `cargo test -p docket-cli --locked --test stalled` → 13 passed, 0 failed, including the new `accounted.kind == "stalled"` assertion for missing design. No shared config, persistence or concurrency change.

## Final checks

`CARGO_BUILD_JOBS=2 RUST_TEST_THREADS=2 nice -n 19 scripts/gate.sh` exited **0**. Rust result lines including guard rerun: 933 passed, 0 failed, 0 ignored. Log: `/tmp/4kb22-gate.log`.

```text
advisories ok, bans ok, licenses ok, sources ok
lint floor ok (68 entries, 6 crates)
crates/docket-platform/tests/boundary.rs: OK
text guard ok (941 tests, 0 expectations)
Ran 10 tests in 0.247s
OK
```

`git diff --check` clean. Main checkout `docket check`: valid, no errors; unrelated uncommitted docket-lqi ticket warnings and docket-4bo.13 claimed with nothing running.

## Try it

In the updated native app, select a project with an approved idle design. Hover the red stalled count, then open Decisions → Work approvals. Compare the count with Stuck. The idle ticket should say “No mockup round is running.” Only a design with options ready should offer View options.

For made-up data, run from `/home/rpmessner/dev/utils/docket-stalledcount`:

```sh
CARGO_BUILD_JOBS=2 RUST_TEST_THREADS=2 nice -n 19 cargo test -p docket-window --locked --lib stalled_matches_work_approvals_across_pickup_states
```

Offscreen screenshots inspected: `.pi/check-4kb22/offscreen-fixture-callout-658.png` and `.pi/check-4kb22/offscreen-fixture-callout-1198.png` in this worktree. Each shows 1 stalled, 1 Stuck and separate pending options. Native GPUI, no preview unit, browser, database or walkthrough recording.

## Not verified / remaining

No live owner data, actual desktop hover, external Rust consumers or other repos’ Stop hooks tested. Tooltip checked via its bound text constant. No remaining build work; publication, installation and ticket close-out belong to the coordinator.
