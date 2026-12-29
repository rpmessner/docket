## Summary

A project set to wait only for risky changes, with "Pull requests over N lines" ticked, now waits only for pull requests that really are that big. Before this, docket couldn't read a pull request's size, so with that tick on every pull request waited.

```diff
 pull show, followed project, approve = risky, size tick at N
   read repos/{slug}/pulls/{n}/files            # already read for the changed-file checks
-    keep filename, previous_filename
+    keep filename, previous_filename, additions, deletions
-  size = unknown                                # always waited
+  size = sum of additions + deletions
+         leaving out change documents under builds/   # brief, report, pr.md that publish adds
+  any counted file without counts -> unknown -> waits
```

No new GitHub call. No project follows settings until docket-n0r.10, so nothing merges differently today.

Tickets: docket-n0r.11

## Evidence

Nothing to try yet: no project follows settings. I checked that GitHub's files listing carries `additions` and `deletions` per file with a live read of pull 611, which also showed about 240 lines of change documents under `builds/docket-t9p/`.

Tests in `pull::receipt::store::tests`, risky project, size tick at 800:
- `a_fifty_line_pull_request_merges_without_approve_under_the_size_limit`
- `a_pull_request_of_exactly_the_limit_is_not_over_it`
- `a_nine_hundred_line_pull_request_waits_and_names_the_size_risk`
- `added_and_removed_lines_are_summed_across_files`
- `a_size_that_cannot_be_read_counts_as_risky`
- `change_documents_under_builds_do_not_count_toward_the_size`: 50 code lines plus 400 under `builds/` merges; 900 code lines still waits; a pull request of only `builds/` files has size 0.

verify-merge passes unchanged: `pull show --json` keeps its six keys.

## Merge Danger

**Door:** two-way

**Blast Radius:** merge-approval

Affects only projects that follow settings, and none do until docket-n0r.10.

🤖 Generated with [Claude Code](https://claude.com/claude-code)
