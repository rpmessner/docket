## Summary

```diff
 docket contract --json
   launcher_fields["ready --go"]:
-    8 fields (started_by missing)
+    every field a ready --go row can emit, including started_by (30)
```

Tickets: docket-n0r.12

docket-n0r.4 added `started_by` to `docket ready --go --json` without declaring it in the contract, and skills' contract test refuses undeclared fields, so go-state couldn't list tickets started by settings (skills sk-04s.7). Now every top-level field a ready row can emit is declared. Nothing is renamed or removed, so v1 snapshot compatibility holds.

## Evidence

- **Before:** the new test `ready_json_declares_every_field_it_can_emit` failed with `ready --go emits undeclared blocked_by`.
- **After:** a unit test serializes a ready row with every optional field present and checks each key is declared; an integration test runs `docket ready --go --json` in a settings-started scratch project, so `started_by` is really emitted, and checks every key is declared. `scripts/gate.sh` passed at the pinned head.

Nothing to try by hand: only the contract list changes.

## Merge Danger

**Door:** two-way

**Blast Radius:** tiny

Additions to one JSON list, plus tests. Only nested keys of `hold`, `held_by` and `send_back` stay undeclared, because the list is flat.

🤖 Generated with [Claude Code](https://claude.com/claude-code)
