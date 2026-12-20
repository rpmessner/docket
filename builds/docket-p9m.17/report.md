# docket-p9m.17 build report

Commit and tested HEAD: `258c92b3fe6d94df1e83317395dfab97e8941f1b` on `fix/docket-p9m.17-epic-close-target`. The worktree is clean and contains the cached integration tip, `9d4c274f6ca2c06c0f2a86c626ce7ad56c5a7cfc`.

## What changed

An unlinked project's exact work branch can target the cached default branch. `Store::allows_pull` admits that pair after the existing recording check, so it still needs owner approval or a valid carry and still waits for blockers. Other heads, including a prefix lookalike, do not get the exception. Linked rules, release preflight, records-only merges, and JSON shape are unchanged. The merge verifier now covers the closing pull with an exact pin, no receipt, and invalid pin controls.

## Evidence

- **RED** — `timeout 600 nice -n 19 env CARGO_BUILD_JOBS=3 RUST_TEST_THREADS=3 cargo test --locked -p docket-cli --no-default-features --test receipt approved_epic_closing_pull_targets_the_default_branch` failed on the original code: `left: "wrong_target"`, `right: "owner_approved"` (exit 101).
- **GREEN** — The same command passed after the fix (1 passed). The full CLI `receipt` test target then passed 28/28, including exact `B → main`, other and prefix-lookalike heads into `main`, and the existing `release_branch` verdict for a declared staging release in a default-work-branch project.
- **Carry** — `timeout 600 nice -n 19 env CARGO_BUILD_JOBS=3 RUST_TEST_THREADS=3 cargo test --locked -p docket-core --test carry a_clean_tip_merge_carries_the_epic_closing_approval` passed (1/1). The fixture merges the cached default tip without edits and gets `Allowed::Carried` at the new head.
- `docket check` in the main checkout returned `valid: true` with no errors; existing warnings remain.

## Review findings

- **Standards — Ready.** No findings. The exception is a pure branch-pair check in the existing target policy; no new lifecycle, I/O, or lint exceptions.
- **Spec — Ready.** No findings after the coordinator clarified release precedence. Exact `B → main` uses the ordinary approval and carry path. The separate staging fixture that returned `release_branch` still does. `B → staging` where `B` is a distinct configured work branch still returns `wrong_target`, even when staging is declared a release branch. Changing that precedence would be a follow-up, not part of this ticket.
- **Risk — Ready.** No findings. The branch pair only removes the target refusal, not recording, receipt, pin, blocker, or linked freshness requirements. Runtime proof: the CLI and three guard paths passed the exact-head and invalid-pin cases; the carry fixture and existing records and linked model suites passed. No live GitHub merge or rendered UI was tested; the brief calls for fixture checks and no visual change.

## Final gates

Ran from `~/dev/utils/docket` with `timeout 3600 python3 ~/.agents/skills/dispatch/scripts/closeout.py gate docket-p9m.17`, passing repeated `--gate` arguments in this order:

1. `nice -n 19 env CARGO_BUILD_JOBS=3 RUST_TEST_THREADS=3 scripts/gate.sh` — exit 0.
2. `python3 -B -m unittest discover -s .agents/skills/verify-merge` — exit 0 (4 unit tests).
3. `timeout 600 nice -n 19 env CARGO_BUILD_JOBS=3 RUST_TEST_THREADS=3 python3 .agents/skills/verify-merge/verify-merge.py "$HOME/dev/dotfiles/agents/claude-hooks" "$HOME/dev/utils/skills/pi/house-guard/index.ts"` — exit 0 (Python, shell and Pi switched; no discrepancies).

Closeout printed `check_gate docket-p9m.17: ok` and `gates fix/docket-p9m.17-epic-close-target: ok`. `builds/docket-p9m.17/gates.json` pins all three exits to the commit above. No build work remains. Scratch command terminals `t452`, `t454`, `t455`, `t456`, and `t457` all exited; no child agents or previews were started.
