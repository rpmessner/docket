# Review: docket-1ph.13 (Mac Ask about this cannot find Herdr)

Coordinator t5cg, 2026-12-21. Report: `builds/docket-1ph.13/report.md`, head `76eaf371a0f7d477831489bd6cbf4e435cb0d2ac`.

Accepted, pending a full gate.
- **The fix:** issue chat focus resolves `herdr-app` through the same desktop search path as coordinator Start. Machine and paired focus share the same command builder.
- **Errors:** a missing executable now reports as such instead of as a plain focus failure.
- **Tests:** two new tests under a restricted PATH failed first, and all 11 pass.
- **Not verified:** the Dock and Finder case on the Mac.

After docket-p9m.19.9 (pull request 506) merges:
1. Merge main, gate once, publish.
2. After install, the Mac check goes to the work_mac checks session with the report's Try it steps.
