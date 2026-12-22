# Review: docket-nwi.41 (`docket stalled --json` slot waits)

Coordinator t5cg, 2026-12-21. Report: `builds/docket-nwi.41/report.md`, head `3a89a101cc6066a6cbde17f5bcdf585a01003111`.

Accepted, pending a full gate.
- **The field:** `slot_waits: [{ticket, job}]` is additive, omitted when empty, and reuses `JobKind`.
- **Tests:** the regression test failed first. 59 slot and 33 stalled tests pass.
- **One read:** a probe shows the command makes a single wait-history read and takes no ranking lock.
- **Old output:** the unscoped JSON fixture is byte-identical when nothing waits.

The gate stopped only on main's known forge boundary failure. After docket-p9m.19.9 merges: merge main, gate once, publish.

After merge:
- Tell skills (t5c8) the field has landed, for sk-xr6.55's reader.
- Add the report's `launcher_fields` entries to docket-nwi.35's contract.
