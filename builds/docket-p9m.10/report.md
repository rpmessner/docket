# Build report: docket-p9m.10

## What changed

`Store::merge_verdict` checks the head branch's ticket after exact-head or carried owner approval and the applicable live checks. It uses the same local and configured foreign ticket snapshot as `docket ready`. An open blocker returns `blocked` with its ID; an unreadable foreign blocker returns `unavailable` (exit 1). Closing the blocker restores the approval without a new click or a new commit. `records_only` is exempt. Nothing changes in the window or receipt writes.

`docket pull show --json` stays at version 1. Only `blocked` adds `blockers`; it sets `approved: false` and `approved_at: null`. CLI text names the blockers, and `docket pull show --help` lists every verdict and the two reason-specific fields. The built-in skill reflects the new verdicts without telling agents to merge when a guard refuses.

## Evidence

- `cargo test --locked -p docket-core -p docket-cli --no-default-features --test merge_order --test receipt`: 10 merge-order, 25 CLI receipt, and 11 core receipt tests passed. The fake-`gh` test checks the same approved head as its foreign blocker goes from open to closed to unreadable. Inverting the blocker condition made that test fail on the missing `blockers` field; restoring the condition passed.
- `cargo test --locked -p docket-cli --no-default-features --test help`: 11 passed. Inspected `target/debug/docket pull show --help` after building the CLI.
- `python3 -B -m unittest discover -s .agents/skills/verify-merge`: 4 passed. The full `verify-merge.py` run against the local Claude hooks and Pi guard exited 0: 71 receipt cases, 441 file sets, 137 command checks, zero discrepancies. Python, shell and Pi refused `order-blocked` and `order-unreadable` and allowed the same pin in `order-closed`.
- `docket check --json` in the main checkout: valid, zero errors; unrelated ticket and liveness warnings remain.

## Review

- **Standards:** No open Critical or Important findings. Fixed Clippy's `manual_map` finding in CLI detail formatting, then reran the gate. No lint suppressions or lifecycle changes.
- **Spec:** No open findings. Core fixtures cover local and foreign blockers, exact and carried approvals, linked Rule 5 precedence, branches without tickets, and the records-only exemption. Release/type rules and window work are outside this ticket.
- **Risk / Merge Danger:** No guard change needed: `blocked` is not approved, and the three guard paths refused it in the external harness. Unchanged reasons retain their existing JSON shape. No receipt or ticket format changes. The local check uses a live ticket snapshot, so edits after the verdict are not part of GitHub's atomic head pin. The local shell and Pi guards still report carried approval as not enabled; this build does not enable it.

## Final gate

Ran from `~/dev/utils/docket` after merging integration tip `58c4e1e1fdc282ea71ae6648c096000e14fc321d`. The command ran the gate in `~/dev/utils/mergeorder` and recorded exit 0 in `gates.json` for clean HEAD `313afcef268570cc73cfede6e870ab8bcf3c6ea9`.

```sh
cd ~/dev/utils/docket
timeout 3600 python3 ~/.agents/skills/dispatch/scripts/closeout.py gate docket-p9m.10 --gate 'nice -n 19 env CARGO_BUILD_JOBS=3 RUST_TEST_THREADS=3 scripts/gate.sh'
```

```text
check_gate docket-p9m.10: ok
gates feat/docket-p9m.10-merge-order: ok
```

Commits: `ffda4363` verdict and tests, `f4740413` external verifier cases, `8182435b` Clippy fix, `4b578394` CLI help, `313afcef` integration merge. No child agents or scratch windows. Gate terminals `t314`, `t316`, `t319`, and `t31c` are finished; the first run failed on the fixed lint, and the middle two were stopped for the help change and integration update, respectively.

No remaining build work. No live GitHub merge was attempted; publication and ticket close-out belong to the coordinator.
