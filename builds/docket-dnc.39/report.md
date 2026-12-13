# docket-dnc.39 — Go on a stale claim

Branch `fix/docket-dnc.39-stale-claim-go`, base `7b0fcfd086b6cc20c2916c02b185e4f5fba86956`. Both commits passed hooks. No push or PR.

- `856217c381715bcb6c9f21bdb994cb5cb50c86f8` — core eligibility, CLI outputs and regressions
- `407323d27704c23c867a5db24724e0109859516b` — window readiness, labels and wake regression

## Cause and change

`Repository::ready` required `open`. The window compared successive `ready_go` sets, so an owner mark saved on an old `in_progress` claim never entered either queue. Graph rendering also overrode node state from status.

Core now uses the Graph work state for readiness. Live ticket labels win, including for open tickets. Missing or incomplete Herdr snapshots fall back to `in_progress`. The CLI warns on stderr when liveness is unknown, preserving the JSON array even when empty. `ready --json` and `ready --go --json` add **`stale_claim: true`** only on stale rows. `check` warns without failing. Status and mark storage are unchanged. Capacity, batch eligibility, ages, Timeline, Graph and Board use the same rule. Card and drawer say “claimed, nothing running”.

The window reads one bounded Herdr snapshot per disk reload, even when visibility polling is paused. It compares disk candidates independently of optimistic edits and filters entering IDs by liveness before sending. Poll changes alone don't resend a mark. A mark made during an outage on an in-progress ticket remains suppressed under fallback; there is no new retry mechanism.

## Verification

- Before the fix `cargo test -p docket-cli --no-default-features --locked --test graph stale_claim_go` got `[]` instead of one row. `cargo test -p docket-window --locked stale_claim_go` confirmed the owner mark persisted but recorded `""` instead of the ready line. Both passed in the gate; two reloads produced exactly one `[docket] ready: test-1.1` with the stub.
- `python3 crates/docket-cli/tests/commands.py "$PWD/target/debug/docket"`: 22 passed, including capacity, live exclusion and unknown fallback. `docket check` valid. `git diff --check` clean.
- Scratch Orchard checkout, stub Herdr, workspace 15 silent: `fruit-elm` remained `in_progress`, returned in `ready --go` with `stale_claim: true`, and `check` warned. Inspected [Board capture](evidence/board.png) and drawer. Closed PID 678394; remaining docket PID 352966 had the normal runtime, not the scratch path.
- `scripts/gate.sh` exit 0, tail:

```text
advisories ok, bans ok, licenses ok, sources ok
lint floor ok (68 entries, 6 crates)
crates/docket-platform/tests/boundary.rs: OK
test tests::platform_names_stay_in_platform ... ok
text guard ok (235 tests, 0 expectations)
Ran 10 tests in 0.387s
OK
```

## Review against base

Standards: ready. Existing wake membership machine retained; no protected changes or new dependencies. Spec: ready for stale-claim acceptance. No merge with docket-dnc.38 tested; reconcile `ready_go_with_live`, batch selection and window disk candidates with its mark source, then rerun both regressions.

**Skills coordinator:** retire the stale-claim workaround once deployed. `go-state.py` is not fully redundant if you still need `go_outside_queue` for blocked/deferred direct marks or its exit-code contract. This fix intentionally does not make those tickets ready.
