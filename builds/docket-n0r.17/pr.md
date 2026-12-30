## Summary

Tickets: docket-n0r.17

The skipped-review recheck now uses the same rule lookup as `docket repo rules`: the project settings, made stricter by the build's copy, with the ticket's own exceptions applied on top. Before, the recheck used only the project's factory rule.

```diff
 Store::review_skipped
-  answer = rules::answer(factory settings, ticket, pull)
+  answer = ticket_rule_answer(main, factory, id, ticket, pull)   # shared with `repo rules`
+  unreadable rule -> still refuses (fail closed)
```

## Try it

In the worktree, run `cargo test -p docket-cli --no-default-features --locked --test receipt ticket_rule`. It builds scratch repositories and checks a stricter and a looser ticket rule, comparing `docket repo rules --pull` with `docket pull show`.

## Evidence

- **Before:** under a stricter ticket rule, the CLI allowed a skipped review. Under an owner-approved looser rule, it refused one.
- **After:** both pinned-head regressions pass, along with the unreadable-rule test and the check that an agent can't set the looser rule.
- The `verify-merge` unit tests and the full comparison passed across the Python, shell and Pi guards: 66 CLI and 11 core receipt tests. Formatting and `docket check` passed.
- The repo's full checks run once, just before the merge, on the final code merged with main.

## Merge Danger

**Door:** two-way

**Blast Radius:** merge checks

This changes when a skipped review blocks a merge for tickets that have their own rule. Projects without ticket rules get the same answer as before. An unreadable rule still blocks.

🤖 Generated with [Claude Code](https://claude.com/claude-code)
