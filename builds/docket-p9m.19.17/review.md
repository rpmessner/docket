# Review: docket-p9m.19.17 (rebuilt ticket with saved worktrees)

Coordinator t5cg, 2026-12-22. Report `report.md`, head `a9036d70a82a58d58452b9bfdc096041af1687f5`.

Accepted. The cause is found in the live data: the check required exactly one worktree, and nwi.15 has three. The fix matches the loop's path and branch to one readable checkout. The test went red then green with p9m.19.16's tests still passing. Admission is unchanged, and the collision checks and the gate pass.
