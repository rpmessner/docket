# Review: docket-nwi.32 (released self slot stays taken)

Coordinator t5cg, 2026-12-21. Report: `builds/docket-nwi.32/report.md`, head `22e09f2b2b936b5a61aae853bd7696226e598f36`.

Accepted, pending a full gate.
- **The fix:** an ungranted turn no longer owns a self slot, so the existing `Freed` transition gives the slot back when its terminal closes. That's 3 changed lines in `reading.rs`.
- **The regression test:** it runs the real binary and failed first, reading `running 1, free 0`.
- **Other checks:** all 59 slot command tests and all 8 collision searches pass.

The gate stopped only on main's known forge boundary failure. After docket-p9m.19.9 merges: merge main, gate once, publish.
