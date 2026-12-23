## Summary

Tickets: docket-vra
Design: None: nothing a user sees changes.

Listing questions works when the repo is reached through a symlinked path, as on the Mac. `Questions::list_for` compared the caller's path spelling with Git's physical path, missed the already validated ticket snapshot and parsed the tickets again.

```diff
 Questions::list_for(checkout, snapshot)
   same path spelling -> reuse the snapshot
+  different spelling -> compare canonical checkout paths; same directory -> reuse the snapshot
   different directory or unresolvable -> load the main checkout separately
```

## Evidence

- **Before:** `question_list_uses_the_validated_ticket_snapshot_under_a_symlinked_parent` failed with `Parse` (`expected opening --- line`), matching the Mac failure.
- **After:** all 11 question tests pass, including with `TMPDIR` set to a symlink on Linux. The original snapshot test passes 5 of 5 that way.
- **Not verified:** native macOS. The Mac checks session runs `scripts/mac/check.sh --full` after the merge. Its window steps also need docket-e7x.6.

## Merge Danger

**Door:** two-way

**Blast Radius:** questions

Compares checkout directories, not the shared Git directory, so a linked worktree is still loaded separately.

🤖 Generated with [Claude Code](https://claude.com/claude-code)
