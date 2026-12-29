# Review: docket-e7x.8 (updater crashes when a hand install holds the install lock)

Coordinator t5cg, 2026-12-22. Report: `builds/docket-e7x.8/report.md`, head `6f86e6b99fc0fde0535d703efc5efbecbcdd6440`. Built on docket-e7x.4's branch (merge `35b3fab7`).

Accepted.
- **The fix:** `Updater.run` catches `BlockingIOError` only while acquiring the lock and returns `Retry`. A staged build is kept, not discarded. The scheduled poll records "waiting for the install lock" with no failed check-in.
- **Diff:** this ticket's own commit changes 3 files, 73 insertions and 13 deletions: `updater.py`, `updater_schedule.py` and `updater_checks.py`.
- **Tests:** the two-process regression failed first with the escaped `BlockingIOError`. The updater suite (51) and script tests (91) pass, and all three final gates pass.
- **Protected:** `scripts/`, so the owner approves on the pull request.

Open:
- The Mac check of the two lock tests was requested from work_mac/t28 at 6f86e6b9.
- Publish after docket-e7x.4 merges.

## Publish

Coordinator t5cg, 2026-12-23. The Mac check passed at 6f86e6b9 (mac/t28: both lock tests ok, live install unchanged), and docket-e7x.4 has merged (#537), so this publishes now.
