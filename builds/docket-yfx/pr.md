## Summary

Docket stops spending the GitHub allowance on reads it does not need, stops calling good pictures missing, and shows a build's question while its pull request is open.

```diff
 docket connect
-  list every project's open pulls, each time it offers work
+  list them only for projects that enforce collisions
-  re-read each waiting merge every 15 seconds
+  re-read it after 5 minutes, 1 minute once approved, or when the local record changes
-  refuse a build's question when its ticket has an open pull
+  file the question, without asking GitHub

 window
-  re-read finished pulls every 15 seconds
+  every 5 minutes

 tests
+  signed out of GitHub (.cargo/config.toml)

 pull evidence, when the ticket already describes the look
-  needs a "Design: Specified" line and a "Visual change" line
+  the ticket and the picture table are enough
-  "TICKET/sidebar (List, wide)" is an unapproved name
+  the words in brackets are read as the state shown
-  an extra row such as "List" blocks the pull
+  extra pictures are allowed
```

Tickets with a picked design keep the strict picture checks. Only the owner's approval still merges a pull.

Tickets: docket-yfx

## Evidence

- **Before:** `docket connect` made 19 `gh` calls in 45 seconds.
  **After:** none in 50 seconds, measured on the installed version with five open runs.
- **Before:** `a_build_can_ask_the_owner_while_its_pull_is_open` fails with "This ticket already waits on https://github.com/demo/app/pull/43."
  **After:** it passes.
- **Before:** `docket pull check-body` reports 5 gaps for #724's first description and 8 for #723's.
  **After:** none for either.
- `offering_work_asks_github_nothing` also fails without the polling fix and passes with it.
- Full suite on this branch: 2388 passed, 0 failed. Clippy with warnings denied, formatting, the text guard and the lint floor pass.
- No pictures: no screen layout changes. The Review desk lists fewer missing items.

## Merge Danger

**Door:** two-way

**Blast Radius:** moderate

A merge made on GitHub can take up to 5 minutes to show in docket. An approval or a card move in docket is still picked up right away.

🤖 Generated with [Claude Code](https://claude.com/claude-code)
