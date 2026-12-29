# Review: docket-n0r.1

Coordinator t805, 2026-12-25. `report.md`, head `e21075ea`. Accepted.

- Baseline committed first (`2345e14c`, 216 verdicts and 6 stage routes) and unchanged after the move: `todays_answers_are_unchanged`.
- Merge verdict: the old `changes_allowed && gate_head == head` filter is now facts fed to `rules::answer`. `ChangeCheck::Unreadable` maps to named folders `Unreadable`, which counts as a match, so Approve is still asked for. Gate at another head is `Unmet`. Matches today.
- verify-merge run by the coordinator on the branch: 79 receipt cases, 5 carry cases, 441 file sets and 137 command checks, 0 mismatches, Python/shell/Pi switched, exit 0.
- Contract unchanged; `docket repo rules` is new and read only, read by nothing yet.
- Accepted gaps: the report's five spec-versus-code differences (today's code kept, per the brief); `--pull` not run against live GitHub.
- Gates: gate.sh ok at e21075ea. Publish reruns it.
