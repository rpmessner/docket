## Summary

Each pull request list read costs GitHub less: the list asks only for plain fields, and check results and file lists are fetched per pull request only when they could have changed.

```diff
 read pull requests for a repo
-  gh pr list --json …,statusCheckRollup,files     # nested checks and files for every PR, every read
+  gh pr list --json <plain fields>
+  for each PR
+    if new head, or checks pending, or no checks seen twice yet
+      gh pr view <n> --json statusCheckRollup,files
+    else reuse the cached checks and files
```

- A pull request whose check list is empty on two reads of the same head counts as having no CI, and stops being fetched (none of the owner's GitHub projects runs CI today).
- A push changes the head and refetches; pending checks keep being fetched until they finish, so CI finishing still shows.
- The rows on the Pull requests screen are built by the same code as before. Other readers (CLI, merge info, notices) are unchanged.

Tickets: docket-s24.3

## Evidence

GraphQL requests per read for a repo with N open pull requests (N ≤ 100) and no CI:

| | First read | Second read | Every read after |
| --- | --- | --- | --- |
| Before | 1 (with nested checks and files) | 1 | 1 |
| After | 1 + N | 1 + N | 1 (plain fields only) |

Tests (`pulls/tests/cheap_list.rs`):
- `list_query_omits_checks_and_files`
- `unchanged_head_with_finished_checks_asks_only_the_cheap_list`
- `changed_head_refetches_that_pulls_checks_and_files`
- `pending_checks_are_refetched_until_they_finish`
- `a_full_reply_is_used_as_it_is`
- `no_checks_are_refetched_until_empty_twice_then_only_the_cheap_list`
- `ci_that_registers_late_still_updates`
- `head_change_after_settling_refetches`

Not measured: GraphQL points per read on live GitHub. Known limit: CI that first appears after a head has settled as having none shows at the next push.

Nothing to try: nothing on screen changes.

## Merge Danger

**Door:** two-way

**Blast Radius:** pull-list

A wrong cache rule would show old check results on the Pull requests screen; head changes and pending checks always refetch.

🤖 Generated with [Claude Code](https://claude.com/claude-code)
