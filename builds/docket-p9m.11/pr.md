## Summary

Tickets: docket-p9m.11
Design: None: nothing a user sees changes.

docket now records which epic a work branch serves and until when. It warns when that branch should go back to main, and keeps agents out of release branches such as staging.

```diff
 docket.toml
   work_branch = "feat/…"
+  work_branch_epic  = "<epic id>"
+  work_branch_until = "epic-close" | "<RFC 3339 date>"   # free text refused
+  release_branches  = ["staging"]                         # never also the work branch
```

```text
docket check / docket branch --json  → warnings[] (never errors), from cached refs, no fetch:
  epic closed · end date reached · default branch's oldest missing first-parent commit > 72 h old
  · work branch with no epic or end recorded
merge verdict, after target, recording and linked checks:
  pull request into a release branch     → release_branch (approved false); no receipt or records rule overrides it
  records-only into the default branch   → records_only also when the default branch is the work branch
```

## Evidence

- **Branch warnings:** 7 tests cover each warning and the refused configurations. The split-desk replay warns on 2026-12-14, when its epic closed, and clears once main drops the work-branch keys.
- **Receipts:** 27 tests, covering `release_branch` and records-only into main.
- **verify-merge:** 76 receipt cases, 441 file sets and 137 command checks, with 0 discrepancies. Python, shell and Pi agree. The records model passed 9,072 cases.
- **Gate:** gate.sh, verify-merge and the CLI command contract suite are recorded with closeout.

## Merge Danger

**Door:** two-way

**Blast Radius:** merge approval

- **Release branches:** a pull request into a declared release branch now always reads not approved. Guards already refuse that.
- **Records into main:** records-only pull requests into main can merge without Approve when main is the work branch and `records_merge` is on.
- **Closing pull requests:** while a work branch is configured, an epic's closing pull request into main still reads `wrong_target`. That's docket-p9m.17.
- **Warnings only:** the new branch warnings never block a build.

🤖 Generated with [Claude Code](https://claude.com/claude-code)
