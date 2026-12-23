# Review: docket-vra (symlinked repo path misses the ticket snapshot)

Coordinator t5cg, 2026-12-21. Report: `builds/docket-vra/report.md`, head `e57a3164c6c707b53b578455112833c732f65b15`.

Accepted, pending a full gate.
- **Cause and fix:** a product bug. `Questions::list_for` compared the caller's path spelling with Git's physical path, missed the validated snapshot and reparsed the tickets. It now compares the paths properly.
- **Tests:** a new Linux test under a symlinked parent failed first. All 11 question tests pass, and the original test passes 5 of 5 with a symlinked TMPDIR.
- **guard.rs:114:** a different bug with the same path shape, fixed earlier.

The gate stopped only on main's known forge boundary failure.

After docket-p9m.19.9 merges:
1. Merge main, gate once, publish.
2. Ask the work_mac checks session to run `check.sh --full` at the merged head. That also needs docket-e7x.6 for the window steps.
