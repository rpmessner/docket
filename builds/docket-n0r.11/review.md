# Review: docket-n0r.11

Coordinator t805, 2026-12-26. `report.md` (7c17ce2f) and `report-r2.md` (529f017e). Accepted after one fix round.

- The size risk sums added plus removed lines from the pull files listing docket already reads (`repos/{slug}/pulls/{n}/files`); the jq filter keeps two more fields, no new GitHub call. I confirmed GitHub returns `additions` and `deletions` per file with a live read of pull 611.
- Round 2: the same read showed published pull requests carry their change documents under `builds/<ticket>/` (about 240 lines on 611). Those are left out of the sum, through the records-only rule's path test (`under_any`, shared constant `CHANGE_DOCUMENTS`); a rename counts unless both sides are under `builds/`.
- Unknown still never loosens: an unreadable list or a counted file without counts makes the size unknown, so a risky project with the size tick waits.
- `pull show --json` keeps its six keys; verify-merge passes unchanged.
- Gates: gate.sh, verify-merge unit tests and verify-merge.py ok at 529f017e. Publish reruns them.
