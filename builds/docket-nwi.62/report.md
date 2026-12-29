# docket-nwi.62 report

## Cause
Every pickup path built the "open pull request" fact from the forge listing, and a failed read became an empty listing.
- `docket ready --go` (`Facts::read_with_reviews`): `reviews(root)` returned `None` on failure. `base_pickup` took that as "no review", so the ticket fell through `pickup::dispatch` to `Unclaimed`.
- Stalled ledger (`Evidence.pulls`): same. A failed read became an empty map, then `Facts::observed` gave `Some(empty)`, then `Unclaimed`.
- Window (`go/pickup.rs`): `Feed::branch_pull` returned `None` when the cached listing had an error, so `Unclaimed`. The wake path (`may_offer_ready`) then offered the ticket again on every reload, giving the repeated `recheck: unclaimed` lines.

## Fix
A failed read is now unknown, not empty. New `pickup::pull_by_stage(ticket)` is local evidence: stage `merge-approval` means the pull request is published. When the read failed, that stage counts as an open pull request, so the ticket reads `in_review` (the window shows `waiting_on_you`, as it already does for open pulls). The flag is `Facts.pulls_unknown` (CLI), `Evidence.pulls_unknown` (stalled) and `Feed::read_failed` (window: listing has an error). With a working read nothing changes: the flag is false, and a ticket at merge-approval with no matching pull still reads `unclaimed`, as today. No GitHub requests were added (`pull_index` is still called once). Wake needed no change, because it acts on `pickup != Unclaimed`.

## Contract
Unchanged. No new pickup value; `in_review` is reused.

## Tests
Red, then green (each confirmed failing with the fix disabled):
- `output::tests::a_failed_pull_read_at_merge_approval_is_not_unclaimed` (a)
- `output::tests::a_working_pull_read_at_merge_approval_reads_in_review` (b; also an empty working read stays `unclaimed`)
- `output::tests::a_failed_pull_read_without_a_published_pull_still_reads_unclaimed` (c; stages `build`, `publish` and none)
- `input_tests::wake::unreadable_pulls_at_merge_approval_do_not_wake_as_unclaimed`: stub `gh` answers "API rate limit already exceeded"; pickup is not `unclaimed` and no wake message names the ticket.

## Gates
`cd ~/dev/utils/docket && timeout 7500 python3 ~/.agents/skills/dispatch/scripts/closeout.py gate docket-nwi.62 --gate-timeout 7200 --gate 'nice -n 19 env CARGO_BUILD_JOBS=3 RUST_TEST_THREADS=3 scripts/gate.sh'` passed at HEAD `f7a4d840` ("gates fix/docket-nwi.62-unknown-pr-read: ok"). The first run failed on clippy `disallowed_methods` (`fs::write` in my test); fixed in the second commit.

Commits: `492bab40` (fix and tests), `f7a4d840` (test writer).

## Review notes
- Standards: follows the existing Facts/Evidence style, no abstraction beyond one 3-line helper. Fixed: clippy `fs::write`.
- Spec: goal met for CLI, stalled and window paths. Open question, not blocking: only stage `merge-approval` counts as local evidence. A ticket at a later stage (`integrate`, `close-out`) with a failed read still reads as today. The brief named merge-approval only.
- Risk: no persistence or wire change. `Evidence` gained a field (`Default` keeps it false); `remote.rs` passes false because its pulls are a known list.
- Unverified: not run against live GitHub; the rate-limit case is simulated with a failing `gh` stub. `slot_waits` in the window uses an empty `Feed`, so it never sees `read_failed` and ranking is unchanged.
