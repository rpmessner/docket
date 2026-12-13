# Review: docket-dnc.4 round 1 (coordinator)

Gate passes when re-run. `docket check` and `foreman check` agree (exit 0) on dotfiles, skills, docket and ui-o-matic. One Important finding.

## Important

1. **`doc path` output when piped.** `docket doc path report <id> --next` prints `{"path": "..."}` when piped; `foreman doc path` prints the bare path, and JSON only with `--json`. Every caller uses it as `$(… doc path …)`, so JSON here breaks them at cutover, and the ticket's acceptance says `doc path` output equals foreman's for every kind. Make `doc path` print the bare path followed by a newline unless `--json` is given, on a terminal and when piped. This is a deliberate exception to "JSON when piped" (spec decision 10) for the one command whose output is a single value used in command substitution; say so in a code comment and in the report. Add a test that runs it piped without `--json` and compares with the bare path.

One new commit on the same branch, report as `report-r2.md` beside the first, then send its path.
