## Summary

Tickets: docket-5tz
Design: None: nothing a user sees changes.

A ticket counts as in review only when a pull request is really for it. A pull request whose text merely mentions a waiting ticket no longer hides that ticket from Stalled.

```diff
 pull counts for ticket T when
-  branch, title or body names T
+  branch names T as a whole token
+  or title names T as a whole token
+  or it changes tickets/T.md          # from files gh pr list already returns; no new call
```

`docket stalled` (`stalled.rs`) and the window's pickup (`pulls.rs` `ticket_reviews`) both use the new rule (`forge::review_tickets`). The board's standalone pull tiles still read the body (`pull_tickets`, unchanged).

## Evidence

- **Reproduced first:** with a body-only mention, `review_without_terminal_agrees_across_commands` expected `stalled` and got `in_review`. That row now expects `stalled` and passes.
- **New CLI test:** `pull_reviews_a_ticket_only_through_branch_title_or_its_file` covers five cases:
  - a body-only `Tickets:` line stays stalled;
  - prose stays stalled;
  - a title match is in review;
  - a changed `tickets/<id>.md` is in review;
  - `feat/docket-dnc.37.31-index` doesn't match `docket-dnc.37.3`.
- **Whole IDs:** `review_tickets_ignore_the_body_and_match_whole_ids` in core checks that `docket-nwi.1` doesn't match `docket-nwi.11`. A window unit test covers the same rule.
- **Not verified:** nothing ran against live GitHub. The tests use the fixture `gh` and the window's unit seam.
- **Gate:** the full gate is recorded with closeout.

## Merge Danger

**Door:** two-way

**Blast Radius:** Stalled accounting

- **Pull requests that name their ticket only in the body stop counting.** That includes the `Tickets:` line. Build pull requests use `feat/<id>-…` branches and titles ending `(<id>)`, so they still count.
- **Minor CLI/window difference:** a pull request that only deletes a ticket file counts in the CLI and not in the window. `gh pr list` gives no change type.

🤖 Generated with [Claude Code](https://claude.com/claude-code)
