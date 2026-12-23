## Summary

Tickets: docket-2tn
Design: docket-2tn docket-q-212feb14d3832d0a 2ad41063fa89d21dc7f4427980bd053289f90f131e75a9ce8bb2931e7c8c3f9d Counted
Visual change: docket-2tn/project-badge-1198-dark: The project badge reads 2 instead of 1 with a review waiting.
Visual change: docket-2tn/show-decisions-total-1198-dark: The total beside Show decisions reads 2 instead of 1 with the desk hidden.
Visual change: docket-2tn/project-badge-658-light: The project badge reads 2 instead of 1 with a review waiting.
Visual change: docket-2tn/decisions-tab-total-658-light: The Decisions tab reads 2 instead of 1 with a review waiting.

A waiting research review now counts toward the project badge and the Decisions total. With one open question and one waiting review, both read **2**. Accept returns both to **1**. Questions stays at **1**, and the `Results · 1` button above the queue goes away once the last review is accepted. A project badge with only a review waiting opens Results; other badge destinations keep their order.

```diff
 waiting items counted in the badge and Decisions total
   open questions
   owner steps
+  research results waiting for review   (one filter, shared with the Results queue)
```

## Try it

Open docket on a project that has one open question and one research result waiting. The project badge and the Decisions total read 2. Accept the result: both drop to 1, and the Results button above the queue disappears.

## Evidence

Captured: 679b574191c8939b34a607dca786712578865c73 e75cae35900e9f1aa00386a05a737811dad89d83

- **Tests:** the original regression showed 1 instead of 2 while a review waited. All 13 Results tests and 22 Review desk tests now pass. They cover review-only routing, questions first when both wait, the hidden Decisions count, and the Results button going away after Accept.
- **Pictures:** each After matches the owner's picked picture exactly (`magick compare -metric AE` 0 for all four). They are native captures of made-up data at 1198 dark and 658 light, with no tab bar in frame.
- **Gate:** `scripts/gate.sh` passes at 8776b1a7.

## Merge Danger

**Door:** two-way

**Blast Radius:** decision-counts

Counting only. No change to persistence, wire formats or the Accept write path.

🤖 Generated with [Claude Code](https://claude.com/claude-code)
