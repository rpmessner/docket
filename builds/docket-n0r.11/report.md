# docket-n0r.11 report

Branch `feat/docket-n0r.11-pull-size`, HEAD `7c17ce2ffd87bd397b9b94549a3480856628ae28` (one commit on base ff3339fb). Not pushed.

## What changed
A project set to wait only for risky changes, with the size tick and a limit, now waits only for pull requests over the limit. Size is the added plus removed lines GitHub reports.

- **GitHub read that carries the lines:** the per-page `repos/{slug}/pulls/{n}/files` listing docket already reads for the changed-file checks. Its `--jq` filter kept only `filename, previous_filename`. It now also keeps `additions, deletions`. No new GitHub call.
- `ChangedFile` (`pull/records.rs`) gains `additions` and `deletions` as `Option<u64>` (serde default), and derives `Default`.
- `merge_settings::changed_lines` sums added plus removed over a `FileList::Complete`. It returns `Fact::Unreadable` for an unreadable list or any file missing a count. It uses saturating addition. `receipt/store.rs` now passes it as the `size` fact instead of the fixed `Unreadable`.
- The other `ChangedFile` literals in tests got `..Default::default()`. The jq string asserted in `docket-cli/tests/receipt.rs` was updated.
- The guard-visible answer is unchanged (same six keys), so verify-merge's followed cases are not extended.

## Evidence
New tests in `pull::receipt::store::tests`, risky project, size tick, limit 800:
- `a_fifty_line_pull_request_merges_without_approve_under_the_size_limit`
- `a_pull_request_of_exactly_the_limit_is_not_over_it` (800 lines)
- `a_nine_hundred_line_pull_request_waits_and_names_the_size_risk` (the why carries `Risk::Size`)
- `added_and_removed_lines_are_summed_across_files`
- `a_size_that_cannot_be_read_counts_as_risky` (unreadable list, missing counts, one count missing)

The old test `a_risky_project_with_the_size_limit_ticked_waits_on_every_pull_request` is replaced by these.

Focused run, `cargo test -p docket-core -p docket-cli -p docket-window`: 2436 passed, 0 failed.

Final gate, run from the main checkout via `closeout.py gate docket-n0r.11` in terminal t86d (exit 0, `gates feat/docket-n0r.11-pull-size: ok`) at HEAD 7c17ce2f. These are the commands, in order:
1. `nice -n 19 env CARGO_BUILD_JOBS=3 RUST_TEST_THREADS=3 scripts/gate.sh`
2. `python3 -B -m unittest discover -s .agents/skills/verify-merge`
3. `nice -n 19 env CARGO_BUILD_JOBS=4 RUST_TEST_THREADS=4 python3 .agents/skills/verify-merge/verify-merge.py "$HOME/dev/dotfiles/agents/claude-hooks" "$HOME/dev/utils/skills/pi/house-guard/index.ts"`

The gate run was made after the final commit, so it is also the recording of the listed gates.

## Review notes
I reviewed the diff myself, with no subagents.
- **Standards:** the change is small and keeps divergent cases separate: `changed_lines` sits next to `touches_dependencies`. No cleanup beyond the literals the new fields forced.
- **Spec:** all three How-to-check cases are covered by tests. Unknown never loosens a rule.
- **Risk (wire format):** `ChangedFile` keeps `deny_unknown_fields`, and the jq filter now emits two more keys that the struct accepts. The only other consumer of the listing is the `docket-cli` reader, which parses the same type. `docket-cli/src/stalled.rs` has its own separate `ChangedFile`, which I left alone.
- **Not verified:** I made no live GitHub call. The claim that the REST files listing carries `additions` and `deletions` per file rests on GitHub's documented schema. The fake `gh` in the CLI tests asserts the new jq string but does not return those fields.
- **Open:** the checks run through the receipt tests with an injected file list, not through a live `pull show` against GitHub.
