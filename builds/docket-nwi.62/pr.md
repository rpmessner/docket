## Summary

When docket cannot read GitHub (rate limit, offline), a ticket whose pull request is waiting to merge no longer reads `unclaimed`, so the coordinator stops getting `[dispatch] recheck: unclaimed` for it. A failed read is now unknown, not empty, and the ticket's own stage stands in for the listing.

```diff
 base_pickup(ticket)
-  open pull = listing has ticket            # failed read -> empty listing -> unclaimed
+  open pull = listing has ticket
+           || (listing read failed && ticket.stage == merge-approval)
```

The same rule applies in all three places that pick a pickup: `docket ready --go` (`Facts.pulls_unknown`), the stalled list (`Evidence.pulls_unknown`) and the window (`Feed::read_failed`). With a working read nothing changes. A ticket at merge-approval with no matching pull request still reads `unclaimed`.

Tickets: docket-nwi.62

## Evidence

Tests that fail with the fix disabled and pass with it:
- `output::tests::a_failed_pull_read_at_merge_approval_is_not_unclaimed`: failed read at merge-approval reads `in_review`.
- `output::tests::a_working_pull_read_at_merge_approval_reads_in_review`: listed pull reads `in_review`, empty working listing stays `unclaimed`.
- `output::tests::a_failed_pull_read_without_a_published_pull_still_reads_unclaimed`: stages `build`, `publish` and none are unchanged.
- `input_tests::wake::unreadable_pulls_at_merge_approval_do_not_wake_as_unclaimed`: a stub `gh` answers "API rate limit already exceeded"; no wake names the ticket.

Seen live on 2026-12-25: docket-ism (PR #600 open) read `unclaimed` for two hours while GraphQL was rate limited. Not rerun against live GitHub; the rate limit is simulated by the stub.

No new pickup value; the skills contract is unchanged. Nothing to try: no screen changes.

## Merge Danger

**Door:** two-way

**Blast Radius:** pickup

Only the failed-read case changes. A ticket at a later stage (integrate, close-out) with a failed read still reads as today.

🤖 Generated with [Claude Code](https://claude.com/claude-code)
