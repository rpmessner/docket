## Summary

Docket stops waiting for the Dispatch launcher before it installs itself. Skills is deleting the launcher (launch.py and docket_contract.py), so nothing would declare for it, and the scheduled updater would show "Waiting for fork" forever.

Contract v3 is released, so this is contract v4:

```diff
 consumer_contract.json
-  "version": 3,
+  "version": 4,
   consumers:
-    launcher    (dispatch launcher, waits as "Fork")
     guard-hook  (unchanged)
   inventory:
-    slot redeem (non --self) fields, slot redeem.state
-    slot launch-failed
     everything the guard hook uses: unchanged
```

The commands themselves don't change. The launcher-only rows leave the inventory because no consumer depends on them now. Issue-chat discovery still reads the old declaration path, which now has its own name. The README lists only the guard hook and says "Waiting for fork" applies only to older targets.

Tickets: docket-euh.7

## Try it

From the worktree, run `PYTHONPATH=scripts python3 -B -m unittest test_consumer_install`. It installs into throwaway home folders with no `launcher.json` and with a stale one, and both pass. `target/debug/docket contract --json` reports version 4 with only `guard-hook`. Don't install it on this machine yet; see Merge Danger.

## Evidence

- **Before:** on v3, the manual installer refused a missing or stale launcher declaration, and the scheduled updater test reproduced the block.
  **After:** on v4, both accept a missing or stale launcher declaration. A missing or behind guard-hook declaration still blocks automatic updates. Against the released v3 snapshot, preflight still reports `Fork`.
- New snapshot `crates/docket-core/tests/fixtures/consumer-contract/4.json` matches the contract.
- `nice -n 19 env CARGO_BUILD_JOBS=3 scripts/gate.sh` exited 0: all-target Clippy with warnings denied, the workspace suite, 106 script tests and the macOS script suite (one platform skip).

## Merge Danger

**Door:** two-way

Merge only after skills' launcher deletion PR merges. Install only after dotfiles' guard hook declares v4; until then the guard hook is behind and automatic updates wait.

**Blast Radius:** install

A launcher still running against a v4 docket was never tested with it, which is why the merge waits for the deletion.

🤖 Generated with [Claude Code](https://claude.com/claude-code)
