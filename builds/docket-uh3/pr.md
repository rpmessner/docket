## Summary

Tickets: docket-uh3

Design: docket-uh3 docket-q-3ef054976dde2a74 c5719f412b5b64d6719c362bb6a0c4fc2dcf1ac08c63db0b2be3e0a10825d97d Header

D1 of linked code repos: a private ticket folder can name a separate code checkout. Tickets, questions, steps, Go marks and every Docket write stay in the ticket folder; branches and pull requests come from the code repo. Nothing is written to the code repo.

```diff
 docket.toml (ticket folder, committed)
+  code_repo = "./darkroom"        relative to the ticket checkout; may be ignored by Git there
+  work_branch = "develop"         required with code_repo; wins over the code repo's default
 docket branch --json
+  "code_repo": "/abs/verified/path"   only for linked projects; unlinked output unchanged
 pull listings, pickup checks, remote outcomes -> code repo
 project header (Header, your pick)
+  "Code repo ./darkroom · Work branch develop"
+  missing / unreadable: names the path and the fix; tickets stay readable; Pull requests explains
```

Visual change: docket-uh3/working-dark-658: project header names the linked code repo and work branch, dark, 658 px
Visual change: docket-uh3/working-light-658: the same, light, 658 px
Visual change: docket-uh3/working-dark-1198: the same beside Pull requests, dark, 1198 px
Visual change: docket-uh3/working-light-1198: the same beside Pull requests, light, 1198 px
Visual change: docket-uh3/missing-dark-658: header names the missing code repo; tickets stay readable; the Local badge reads 24+ (pull count unknown), dark, 658 px
Visual change: docket-uh3/missing-light-1198: missing code repo above readable tickets and an explained Pull requests pane; Local badge 24+, light, 1198 px
Visual change: docket-uh3/unreadable-dark-658: header names the unreadable code repo with a permissions hint; Local badge 24+, dark, 658 px
Visual change: docket-uh3/unreadable-light-1198: unreadable code repo above both panes; Local badge 24+, light, 1198 px

## Evidence

Captured: b110f3eed3c292a56a6ce29b6a77c314c7b2a600 d8ef0880a98300eccd0ff2f8bedec039ce12df59

- Made-up project. The four working captures match the picked pictures pixel for pixel. The four failure captures differ only in the Local badge: it reads 24+ instead of the mockup's 24, because pull counts are unknown while the code repo is unavailable.
- **Before:** the CLI refused a ticket repo with no remote, `ready --go` reported unchecked pulls, and no header existed. **After:** 11 CLI tests (nested ignored code repo, different default and work branches, uncommitted settings ignored, missing branch refused, `git worktree list` through the returned path); core tests for missing, empty, permission-denied, restored and a changed remote at the same path; window tests for losing and regaining the checkout.
- Code repo files and Git metadata compared before and after: unchanged.
- `scripts/gate.sh` exited 0.

## Merge Danger

**Door:** two-way

**Blast Radius:** repo resolution

Unlinked projects take the same paths as before. The build launcher learns `code_repo` in skills sk-rwl, which merges after this.

🤖 Generated with [Claude Code](https://claude.com/claude-code)
