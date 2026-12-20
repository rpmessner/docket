# Build report: docket-bzn

## What changed

- `docket pull show` can return `type_personal` or `type_prototyping`. Both use the existing six-key v1 JSON with `approved: true` and `approved_at: null`. Exact and carried owner approval still win. Linked freshness, target and recording rules, open blockers, and the records-only fallback still apply.
- The CLI reads `type` and `protected_paths` from the owner's Docket project registry, including its local overlay. It reads the policy blob from the registered skills checkout's cached `origin/HEAD`, not the working tree. Missing or unrecognized policy leaves the production verdict unchanged.
- Typed verdicts need head-bound stage evidence from the local main checkout or a cached records branch. Review evidence can carry along the existing clean-tip-merge walk; the gate must still name the live head. A one-way door, a protected path (either side of a rename), or unreadable or changed pull metadata cannot earn a typed verdict.
- `docket guard paths --json` now exposes absolute `projects` and `projects_local` paths for the guard, honoring `XDG_CONFIG_HOME` and `DOCKET_CONFIG_DIR`. No guard or window code changed.

## Evidence

- RED: `cargo test -p docket-cli --no-default-features --locked --test receipt personal_pull_with_gate` returned `missing` instead of `type_personal`. The guard contract test failed with `missing field projects` before the path keys were added. Both passed after the changes.
- GREEN: `cargo test -p docket-core --locked --lib pull::merge_types` passed all 9 verdict cases. `cargo test -p docket-cli --no-default-features --locked --test receipt --test guard` passed 33 receipt and 2 guard tests. Cases include byte-for-byte production JSON, both typed reasons, a push and a push during pagination, protected paths and renames, one-way doors, records-branch evidence, carried review with a fresh gate, and a typed pull with an open blocker.
- `docket check` in the main checkout returned valid, zero errors, with unrelated ticket and liveness warnings. No live GitHub merge was attempted.

## Review notes

- **Standards:** No open Critical or Important findings. Fixed warning-denied Clippy findings, including explicit handling of unreadable inputs and typed JSON fixtures. No lint suppressions. The verdict is a pure ordered decision, not a new lifecycle.
- **Spec:** No open findings in the agreed stage-move scope. Synthetic clean-tip-merge evidence proves the reader carries review but not the gate. The current producer cannot attest a fresh gate through the specified moves after a tip-merge rerun or a `correct → review` fix round, or when prototyping skips review. Visible `review → try-it → publish` also lacks the specified review marker, and a publish-only document commit can leave the gate marker on the earlier head. These paths do not earn a typed verdict until the `sk-zss.3` producer and `docket-p9m.16` reader land.
- **Risk:** `receipt.rs` exercises the real CLI at the fake-GitHub boundary: production output is unchanged and a moved head during file pagination does not earn a typed verdict. `pull.rs::read_changes` rechecks metadata after paging because the files API is not an atomic, head-pinned snapshot. The merge command's existing server head pin remains required. No receipt format or writer changed.

## Merge Danger

**Door:** two-way. Roll back the reader to remove the two typed reasons.

Do not enable typed project settings before `dot-27g.2` protects the two registry files. This build exports paths; it does not enforce agent write refusal, so that acceptance check belongs to the guard ticket. Current guards still refuse the new reasons until `dot-hfs` teaches them the exact v1 contract. A live typed merge and its Inbox notice belong to the downstream dispatch work (`sk-zss.2`).

## Final gate

Feature commit `ab37b2a3`; passing HEAD `ddc250d02d5ced5e3cbd01e62ce2ce8fa9cb641e` includes integration tip `793ad20291e89ba9098e58b966c2a83f140f1ef5`. The worktree is clean. Ran from the main checkout, with closeout executing the checks in `~/dev/utils/mergetypes`:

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

`builds/docket-bzn/gates.json` records all three commands at exit 0 on that HEAD. No child agents or scratch windows. Finished command terminals: `t31n`, `t31p`, `t31q`, `t31r`, `t31x`, `t31z`, `t321`, `t322`, `t323`, `t324`, `t326`, `t328`, `t329`.
