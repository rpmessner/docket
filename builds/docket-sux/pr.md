## Summary

Tickets: docket-sux
Design: docket-sux docket-q-73b199b377e3f57a 0cacc8efb3ca8597167435995205008db6c5379dde5727c457612b3efa04b43d Chips on the branch row
Visual change: docket-sux/mixed-1198-dark: each pull request card names its project type; a prototyping card lists the build and tests still missing, and a protected-path change reads "Needs Approve: changes protected paths" (1198 dark).
Visual change: docket-sux/mixed-658-light: the same three cards at 658 light.
Visual change: docket-sux/personal-1198-dark: personal cards with two, one and no outstanding requirements as chips beside the branch.
Visual change: docket-sux/personal-658-light: the same at 658 light.

Pull request cards say what kind of project they belong to and, for personal and prototyping projects, what is still missing before the pull request could merge without the owner's Approve.

```diff
 pull request card
   [AL] Local · alpha
+  Personal | Prototyping | Production        (beside the project)
   #84  title
   Mergeable  Open  8d  feat/branch
+  chips on the branch row, from the existing verdict at the displayed head:
+    personal:     gate, review              (whichever are missing)
+    prototyping:  build, tests
+    confirmed protected-path change:  "Needs Approve: changes protected paths"
+    production:   no chips
```

A chip describes missing evidence, never permission: Approve, Send back and the merge verdict are unchanged. The card reads the verdict docket already computes (`Store::merge_evaluation`) for the displayed URL and head.

To confirm a protected-path change the listing makes extra GitHub reads (the changed files, then the live refs again, both paths of a rename), with one shared time limit per project listing and none for production or watch-only projects. If it cannot confirm, the card does not claim a protected-path refusal.

No lint exceptions, no protected files.

## Try it

After this is installed, open Pull requests in a personal or prototyping project. A pull request with a gate or review still missing shows those as chips next to its branch; they disappear as the evidence lands. All projects shows the same on its full cards.

## Evidence

Captured: ebdd0daba673438d93aeee15b92ad090c3724963 f4161942f7082ccc5db205d2ed7b0a00db83901f

- **Before:** `personal_card_shows_both_outstanding_requirements` fails: the Personal label is absent.
  **After:** the pull button tests pass (38), covering gate and review, review only, neither, prototyping, the protected-path refusal, production, chips not carried over from an earlier head, and an already-allowed route not showing another route's requirements.
- The forge reader tests pass three cases: both paths of a rename kept, a mismatched head refused, files discarded if the base moves during paging.
- All eight crops are pixel-identical to the approved pictures, before and after merging `main`.
- Pictures are native captures of made-up projects in a private headless session, cropped to the cards.
- Gate: `nice -n 19 env CARGO_BUILD_JOBS=3 RUST_TEST_THREADS=3 scripts/gate.sh`, exit 0 at f4161942 on base ebdd0dab.

Not verified: macOS; real GitHub (the forge replies are fixtures), including how long the extra reads take on a large queue.

## Merge Danger

**Door:** two-way

**Blast Radius:** pull-cards

Every pull request card gains a label, and listings for personal and prototyping projects make more GitHub reads. A slow GitHub leaves the protected-path check unread for that refresh, and the chip is left out.

🤖 Generated with [Claude Code](https://claude.com/claude-code)
