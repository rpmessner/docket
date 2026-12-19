## Summary

Tickets: docket-4kb.7

Design: docket-4kb.7 docket-q-1b3854e58269d2e5 517f13d0a4bf45bb10219636b57804d7ddc5afdf6bd2ca6f9f274555d1da9efd Two lines

Visual change: docket-4kb.7/question-narrow: the narrowest Decisions pane: a long question title shows two lines, then an ellipsis, inside its card.

Visual change: docket-4kb.7/question-658: the same at 658.

Long titles on Decisions cards no longer run off the card. You reported, with a screenshot of a question ending "…so the rest of t": "the checkmarked item in the sidebar there overflows". This builds your pick, "Two lines".

```diff
 a question card's title, a pull request row's title, a question's recommendation
-  one line, cut at the card's edge with no sign that more follows
+  at most two lines, then "…"
+  the full text when the question is opened or the pull request is expanded
```

The recommendation line had the same fault beside its badge and follows the same rule. Step and work approval cards already fitted and are unchanged.

## Try it

After this is installed: Decisions → Questions with a long question. Its title is two lines ending in "…"; click it and the whole title shows.

## Evidence

Captured: 7f8413e5b1b02374f39e535c524f86781cb5ea55 e5ef1cdf5bd8b428cccee2bd994e11e18755d01d

Offscreen renders of the whole window with a made-up question whose title is 120 characters.

| Change | Before | After |
| --- | --- | --- |
| docket-4kb.7/question-narrow | ![before](https://github.com/rpmessner/docket/blob/44a9f3c2e6db3b6f580425299ced2392a74a2ab3/docket-4kb.7/question-narrow/built-before.png?raw=true) | ![after](https://github.com/rpmessner/docket/blob/44a9f3c2e6db3b6f580425299ced2392a74a2ab3/docket-4kb.7/question-narrow/built-after.png?raw=true) |
| docket-4kb.7/question-658 | ![before](https://github.com/rpmessner/docket/blob/44a9f3c2e6db3b6f580425299ced2392a74a2ab3/docket-4kb.7/question-658/built-before.png?raw=true) | ![after](https://github.com/rpmessner/docket/blob/44a9f3c2e6db3b6f580425299ced2392a74a2ab3/docket-4kb.7/question-658/built-after.png?raw=true) |

- The after pictures are identical to the pictures you picked.
- A new measuring test checks every Decisions card title with 120 and 160 characters at the narrowest pane, 658 and 1198: before, 16 of 30 measurements failed (open and answered questions, collapsed and expanded pull requests); now all pass, including that the full text shows after opening.
- `scripts/gate.sh` exited 0.

**Different from the picture you picked:** nothing.

**Not verified:** not tried in your real window.

## Merge Danger

**Door:** two-way

**Blast Radius:** small

Title layout on question cards and pull request rows.

🤖 Generated with [Claude Code](https://claude.com/claude-code)
