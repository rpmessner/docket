# docket-dnc.14 — self-hosting verified

Clean branch `feat/docket-dnc.14-self-host`. No push or PR.

- `4091baa3c0d45733ad017f38d87f3234db09c84d` — hook, docket.toml, Rust commit fixture and closed child ticket.
- `974c87751407d59045c9bdba95307e5baa34997a` — setup and ticket/document instructions.

## Acceptance

1. Both commits ran the executable `.foreman/hooks/pre-commit` and printed `{"valid":true,"errors":[]}`. `git hook run pre-commit` repeated this with the normal installed binary. `cargo test --locked --test documents repository_hook_rejects` failed against the old hook (different diagnostic), passed after cutover. The fixture runs actual Git commits: `status: broken` fails with the same output as `docket check` (check exit 2); the repaired ticket commits. All seven documents tests passed.
2. With coordinator approval, `docket new` under docket-dnc allocated docket-dnc.15 in this worktree. `docket ready` listed it; `show` returned open; `update --status in_progress` succeeded; `doc path report docket-dnc.15 --next` resolved to the main checkout's builds/docket-dnc.15/report.md. Recorded the test result with `note`, then `close --reason`; `show` confirmed closed. `docket check` and `foreman check` passed with the changes staged and the latter again after commit (`tickets valid`). No stage or questions added.
3. AGENTS.md and README.md use docket. No old commands found in active instructions, docs or hook. Archived briefs/reports, compatibility tests and mod/ are not current guidance and were left untouched. Tracked docket.toml sets prefix docket and empty docs.allow and docs.legacy, matching the registration.
4. Cargo's install metadata identifies the existing ~/.cargo/bin/docket as release; `docket --version` printed `docket 0.1.0`. Also ran the README command `cargo install --path crates/docket-cli --locked` with isolated CARGO_INSTALL_ROOT under target and its bin first on PATH: optimized release, same version, valid check. Did not replace the shared binary.

## Review against 6402d759c64930f4f790bf96d6486e0799f00a5f

- Standards: test reuses existing Git and CLI fixtures, no production Rust, lint or dependency changes. No findings.
- Spec: all four checks above verified. No changes needed. Global cutover remains docket-dnc.11.
- Risk: core.hooksPath is shared across worktrees. Kept its relative value `.foreman/hooks` and made no Git config changes outside the fixture. Verified main's hook hash still matches the base blob 71b4aee and this branch's hook ran on both commits. Other worktrees keep their checked-out hooks. A missing docket on PATH fails closed; README gives installation and clone setup. No open Critical or Important findings.

## Final gate

`scripts/gate.sh` exited 0. Format, Clippy, workspace tests and doctests passed (41 Rust test results, zero failures). Full local log: `target/selfhost-gate.log` in the build checkout. Tail:

```text
advisories ok, bans ok, licenses ok, sources ok
lint floor ok (68 entries, 4 crates)
text guard ok (39 tests, 0 expectations)
.........
----------------------------------------------------------------------
Ran 9 tests in 0.240s

OK
```

No implementation remaining. Coordinator owns integration, publication and closing docket-dnc.14. Combined sibling branches not tested.
