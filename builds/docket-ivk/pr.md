## Summary

```diff
 fn publish_document(path) -> bool
   builds/<ticket>/<file>:
-    not evidence, loop.md, gate-fail-*.log
+    not evidence, loop.md, gates.json, gate-fail-*.log
```

Tickets: docket-ivk

A build's `gates.json` is no longer counted as a change document, the same as `loop.md`, `evidence` and gate-failure logs. closeout never copies it into a pull request, so a "publish change documents" commit that holds one no longer passes as a documents-only commit when a gate result carries over.

## Evidence

- **Before:** the new test `carried_gate_publish_documents_leave_out_the_gates_record` (`crates/docket-cli/tests/receipt.rs`) failed; the other three `carried_gate` tests passed.
- **After:** `cargo test -p docket-cli --test receipt`: 59 passed, 0 failed. `cargo fmt --check` clean. `scripts/gate.sh` passed at the pinned head.

Nothing to try by hand: the change only affects whether a gate result carries over to a publish commit.

## Merge Danger

**Door:** two-way

**Blast Radius:** tiny

One match arm in a refusal filter. It can only make the carry-over refuse more, never less, and only for a publish commit that holds a `gates.json`.

🤖 Generated with [Claude Code](https://claude.com/claude-code)
