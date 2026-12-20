# docket-p9m.15 build report

## What changed

`docket pull show` now reads the exact base branch ref from GitHub for an otherwise clean carry. It makes one additional `gh` call, then checks every carried second parent against the first-parent line of the returned commit using the isolated local Git graph. A second parent outside that line yields `stale`. An unreadable ref or missing local history for that pin yields `unavailable`. Docket does not fetch or move local refs during the check.

Exact-head approval, the records-only rule, linked-repo freshness checks, and the verdict JSON shape are unchanged. A stale carry candidate can still qualify independently under the existing records-only rule.

## Evidence

- Red: `cargo test -p docket-cli --no-default-features --locked --test receipt a_clean_tip_merge_of_a_cached_only_base_commit_is_stale` failed before the fix because the verdict included `approved_head` instead of returning the six-key refusal.
- Mutation: replacing `all` with `any` in the live first-parent check made `a_carry_chain_requires_every_second_parent_on_github` fail the same way. Restoring `all` cleared it.
- Green: `cargo test -p docket-cli --no-default-features --locked --test receipt` passed all 28 tests after the lint fix. The fake `gh` proves one base read for the whole chain, none for an exact-head approval or a locally invalid carry, and rejection of failed, malformed, mismatched, or locally unreadable base pins. A valid carry still works when GitHub's tip advances to a known descendant.
- `python3 -B -m unittest discover -s .agents/skills/verify-merge`: 4 passed. The full `verify-merge.py` run with the supplied Claude hooks and Pi guard exited 0 before the lint-only follow-up: 5 carry cases and 71 receipt cases with no mismatches; carried approval enabled in shell and Pi; Python, shell and Pi switched. The linked model checked 10,080 states and the records model 9,072 with no mismatches.
- Read-only live GitHub probe: `gh api repos/rpmessner/docket/git/ref/heads/feat%2Fdocket-dnc.37.3-split-desk --hostname github.com --jq .ref` returned the exact `refs/heads/feat/docket-dnc.37.3-split-desk` ref.
- `docket check --json` in the main checkout: valid, no errors; existing workspace warnings remain.

## Review findings

- **Standards:** Reviewed against the brief base `9a9b2936` and isolated the worker diff from the coordinator-requested `793ad202` integration sync. Fixed the gate's disallowed `Result::ok` calls with explicit matches. No open findings in this change. The unrelated integration commits were not re-audited.
- **Spec:** No open findings. GitHub validates the exact PR base branch, not a local ref, and every second parent must pass. The local cache check, merge-tree and visual checks remain in place.
- **Risk:** The same `Store::merge_verdict` path requires a validated GitHub pin before returning `Allowed::Carried`; the negative and positive CLI fixtures and mutation test exercise that condition. No open critical or important findings. If GitHub advances to a commit not available locally, a would-be carry fails closed until the checkout has that history. The check remains a snapshot, not an atomic pin on the base branch at merge time. No live PR merge or browser check was run.

## Final gate

Commits: `ada53f24` (carry validation and tests), `3fc25abd` (lint fix). Passing HEAD: `3fc25abd6c4679e0a7e09521293a7656ad86ced7`. Integration base: `793ad20291e89ba9098e58b966c2a83f140f1ef5`.

From `~/dev/utils/docket`:

```sh
timeout 3600 python3 ~/.agents/skills/dispatch/scripts/closeout.py gate docket-p9m.15 --gate 'nice -n 19 env CARGO_BUILD_JOBS=3 RUST_TEST_THREADS=3 scripts/gate.sh'
```

```text
check_gate docket-p9m.15: ok
gates feat/docket-p9m.15-carry-github: ok
```

`builds/docket-p9m.15/gates.json` records exit 0 for the one gate command at the passing HEAD. The earlier Clippy failure is in `builds/docket-p9m.15/gate-fail-1.log`; the final run passed. The worktree is clean. No implementation work remains; publication belongs to the coordinator.

Scratch command terminals, all exited: `t3b5`, `t3bf`, `t3bh`, `t3bq`, `t3bs`, `t3c3`, `t3c5`, `t3c6`. No child agents or scratch windows were started.
