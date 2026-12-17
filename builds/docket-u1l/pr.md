## Summary

Tickets: docket-u1l

Design: docket-u1l docket-q-06c126b3f03b2a63 9ab3b69cb693760f537ca4747ac3ae5b716bc37b87ed8f74be8d05f0e74573f6 Muted count

The Answered tab is an archive, but its count used the same rose pill as tabs that need the owner, so 109 answered questions looked like 109 things waiting.

```diff
 decision tab strip
   Inbox · Questions [1] · Your steps · Pull requests [2] · Work approvals
-  Answered [109]        rose attention pill
+  Answered (109)        plain muted text, like Backlog (2); hidden at 0
```

Visual change: docket-u1l/658-dark: Answered count is plain muted (109), no pill; other tabs keep their badges, dark, 658 px
Visual change: docket-u1l/658-light: the same, light, 658 px
Visual change: docket-u1l/1198-dark: the same in the side pane, dark, 1198 px
Visual change: docket-u1l/1198-light: the same in the side pane, light, 1198 px

## Evidence

Captured: 7c5c9450d97f17372f8ccf8cbabefc59e30115af 26a75866c782add9e43d2430a6038f8e68b778ee

- Made-up project. The After pictures match the picked Muted count mockups.
- **Before:** `answered_tab_shows_a_muted_count_without_attention_badge` failed (`missing Answered count 1`). **After:** it and all 7 `input_tests::answered` tests pass; a colour test asserts no attention ink inside the Answered tab.
- `scripts/gate.sh` passed at 26a75866.

## Merge Danger

**Door:** two-way

**Blast Radius:** tab strip

Presentation only; tab widths are still measured from the same button.

🤖 Generated with [Claude Code](https://claude.com/claude-code)
