# docket-bzn round 2: integration refresh

## What changed

Merged `7a8bc2ed66e4879d6cd71d016e8c9fdc9365f30e` as `bcb6d862f0035db5b9b38c4fdf39f91f75d9da89`. Three files conflicted:

- `crates/docket-cli/src/catalog.rs`: kept both typed allow reasons and the integration branch's `release_branch` refusal in `pull show` help.
- `crates/docket-cli/src/pull.rs`: kept integration's `linked_freshness` helper and added typed pulls to its target-and-recording preflight. A typed pull with no owner receipt still gets a live base comparison when checks pass. Ordinary production pulls retain their prior lookup path.
- `crates/docket-core/src/pull/receipt/store.rs`: kept release-target refusal after preflight and before any owner, typed, or records-only allowance. Kept verdict priority and the open-blocker check for non-release targets.

The p9m.18 Git isolation code and carry tests match the integration parent. Both owner and review carry use that same `GitGraph`. Typed policy still reads only Docket's registry. This build added no Foreman registry reads.

The integration branch advanced during the gate. Merged `fd7d5635b5dca69fc93b991c6cb367b2aac1bc21` without conflicts as final HEAD `f56b0b9eb3282e624cfe7e1a29fa6453e7452016`. The worktree is clean. Nothing was pushed.

## Focused evidence

The new linked typed-pull test first returned `unavailable` instead of `type_personal` with integration's owner-only freshness lookup. After the fix it returned `type_personal` without an owner receipt and `base_behind` when the comparison showed a stale base. A second new receipt test starts with the same eligible typed verdict and then gets `release_branch` after the target is declared a release branch.

Ran both commands on the final merge tree before committing it. Exit 0 for each: 9 core verdict cases, 37 CLI receipt cases, and 2 CLI guard cases. The receipt suite includes byte-for-byte production output and carried review with a fresh gate.

```sh
timeout 600 nice -n 19 env CARGO_BUILD_JOBS=3 RUST_TEST_THREADS=3 /usr/sbin/mise exec -- cargo test -p docket-core --locked --lib pull::merge_types
timeout 600 nice -n 19 env CARGO_BUILD_JOBS=3 RUST_TEST_THREADS=3 /usr/sbin/mise exec -- cargo test -p docket-cli --no-default-features --locked --test receipt --test guard
```

`docket check` in the main checkout returned valid with no errors and unrelated warnings. The final branch diff passes `git diff --check fd7d5635...HEAD`.

## Review notes

- **Standards.** Reviewed against brief base `9a9b2936e13323bff2473dfffc73ebc953d900e8` and isolated this build's delta against its integration parents. No open Critical or Important findings. Integration's whitespace-only warnings on two existing build briefs were left alone. Unrelated integration changes were not re-reviewed as part of this ticket.
- **Spec.** Fixed the linked freshness regression found by the new test. The release refusal takes precedence over typed approval. Exact and carried Approve still win over type rules on non-release targets, and records-only is still the fallback. No changes to stage-log producers, window, or guards.
- **Risk.** The real CLI with fake GitHub verifies that neither a stale linked base nor a release target earns a typed verdict. Production JSON remains byte-for-byte unchanged in the fixture. The external merge-guard verifier passed at the full-gated commit below. No live GitHub merge was attempted. Guards that do not recognize the new reasons still refuse them until `dot-hfs`. The stage-log producer and follow-up reader gaps listed in `report.md` remain outside this round.

## Recorded gate

Full gate passed at `bcb6d862f0035db5b9b38c4fdf39f91f75d9da89`, with cached base `7a8bc2ed66e4879d6cd71d016e8c9fdc9365f30e`. `builds/docket-bzn/gates.json` records that exact HEAD and all three exits as 0. Per the coordinator, the later conflict-free merge to `f56b0b9e` got the focused tests only. The full receipt was not reissued for that HEAD.

```sh
cd ~/dev/utils/docket
timeout 3600 python3 ~/.agents/skills/dispatch/scripts/closeout.py gate docket-bzn \
  --gate 'nice -n 19 env CARGO_BUILD_JOBS=3 RUST_TEST_THREADS=3 scripts/gate.sh' \
  --gate 'python3 -B -m unittest discover -s .agents/skills/verify-merge' \
  --gate 'timeout 600 nice -n 19 env CARGO_BUILD_JOBS=3 RUST_TEST_THREADS=3 python3 .agents/skills/verify-merge/verify-merge.py "$HOME/dev/dotfiles/agents/claude-hooks" "$HOME/dev/utils/skills/pi/house-guard/index.ts"'
```

```text
check_gate docket-bzn: ok
gates feat/docket-bzn-merge-types: ok
```

No child agents or scratch windows. Finished command terminals: `t3gr`, `t3gs`, `t3gt`, `t3gv`, `t3jh`, `t3jj`.
