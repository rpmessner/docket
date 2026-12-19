# docket-5tz report: a prose mention no longer puts a ticket in review

Status: complete at HEAD `96d81782` (branch `fix/docket-5tz-pr-mention`, worktree `~/dev/utils/prmention`). Nothing pushed, no PR opened.

## What changed

A pull counts for a ticket only when:
- its head branch names the ID as a whole token,
- its title names the ID as a whole token, or
- it changes `tickets/<id>.md`.

The body no longer decides review. That covers prose mentions and `Tickets:` lines.

- `crates/docket-core/src/forge.rs`: new `review_tickets(branch, title, paths)` and private `ticket_file`. `pull_tickets` is unchanged and still serves the board's standalone tiles, which read the body.
- `crates/docket-cli/src/stalled.rs`: `docket stalled --json` pull index uses `review_tickets`. The `gh pr list` call already requested `files`; the struct now reads it. No new GitHub call.
- `crates/docket-window/src/pulls.rs`: `Feed::ticket_reviews` (used by `go/pickup.rs` in_review) reads branch, title and changed-file slots from `pull.sources.ordered`, which the listing already parses. The body slot is skipped. No new GitHub call.

## Commits

- `72806b84` fix(docket-5tz): a prose mention no longer puts a ticket in review
- `278f5bfb` test(docket-5tz): use the atomic-file test writers the floor requires
- `96d81782` merge of `feat/docket-dnc.37.3-split-desk` tip `775bfab0` (#408), per your instruction

## Evidence

Reproduction (before the fix): `review_without_terminal_agrees_across_commands` with a body-only mention expected `stalled` and got `in_review` for `docket-dnc.37.3`. This is the bug.

Tests after the fix:
- `docket-cli` `tests/stalled.rs`: 23 pass. New `pull_reviews_a_ticket_only_through_branch_title_or_its_file` covers body-only `Tickets:` and prose (both stalled), title match (in review), changed `tickets/docket-dnc.37.3.md` (in review), and `feat/docket-dnc.37.31-index` (does not match `docket-dnc.37.3`, stalled).
- `docket-core` forge: `review_tickets_ignore_the_body_and_match_whole_ids` passes, including `docket-nwi.1` vs `docket-nwi.11`.
- `docket-window`: new `pulls::tests::ticket_reviews_count_branch_title_and_ticket_files_not_the_body` passes.
- Final gate: `closeout.py gate docket-5tz --gate 'nice -n 19 env CARGO_BUILD_JOBS=3 RUST_TEST_THREADS=3 scripts/gate.sh'` run from `~/dev/utils/docket`, result `gates fix/docket-5tz-pr-mention: ok` at HEAD `96d81782`. Log: `builds/docket-5tz/gate-fail-1.log` is from the first failed attempt; the passing run's log is `/tmp/docket-5tz-gate.log`.

Existing tests changed (intentional, because they encoded body-as-review):
- `review_without_terminal_agrees_across_commands`: the `""` (body only) row now expects `stalled`, not `in_review`. This is the reproduced case.
- `owner_hold_beside_pull_requires_known_terminal_absence` and `fixture_pull_accounts_for_entire_chain_not_id_prefixes`: their "a pull exists" setup wrote an empty `pull` file, which the fixture's gh answers with a body-only mention. They now write `branch match`, the fixture's branch-match response.

## Review notes

Standards: diff reviewed in this session, no subagents. Lint floor: `fs::write` is disallowed in tests, so the new tests use `File::create` + `write_all`. Fixed. `cargo fmt` clean. No warnings.

Spec: matches the Goal and Decisions. Branch and title match by whole token. Changed ticket files are used because the snapshot already carries them. Body-only stays stalled.

Risk:
- Behaviour change, decided by the brief but flagged for you: a `Tickets:` line in the body no longer puts a ticket in review. The `pr` skill's template writes `Tickets:` in Summary. Branch-named PRs (the normal `feat/<id>-…` convention) still count. A PR whose branch and title do not name its ticket will stop counting. Consider whether `pr` should also put the ID in the title.
- Open, minor: `docket stalled` (CLI) counts a changed `tickets/<id>.md` whatever its change type, because `gh pr list --json files` has no change type. The window ignores deleted ticket files (it keeps ADDED/MODIFIED/RENAMED/COPIED). A PR that only deletes a ticket file can therefore show in review in the CLI and not in the window. Fixing it needs a `gh` field that does not exist in `pr list`, or a new call. Not done.
- No persistence, wire-format, public API or concurrency change. `pull_tickets` is kept for the board.
- `docs/specs/design-approval.md` still describes the `Tickets:` line for the design-approval publish check. That is a separate publish path and I did not change it.

Unverified:
- No live GitHub run. Verification uses the fixture gh and the window unit seam, not a real PR.

## Remaining work

- Open: the CLI/window deleted-ticket-file divergence above (decision for you).
- Open: whether `pr` should name the ticket in the title (a skill change, not a build change).

## Try it

Not applicable: no preview, no browser checks (brief says None), and the ticket states `Visual change: No`. The user-visible effect is in Stalled and the in_review marks. I did not start `devserve` or record a walkthrough. Coordinator may still want a manual check with a real PR whose body mentions a waiting ticket.

## Test sessions

None started. No child sessions, no `hc` terminals, no processes left running.
