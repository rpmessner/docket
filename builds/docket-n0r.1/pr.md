## Summary

Docket now works out which stages and approvals apply to a ticket or pull request in one place, and says which rule decided each. Nothing changes for any project: today's answers were saved first and still match.

```text
rules::answer(settings, ticket, pull?) -> Answer
  start, design pick
  stages: [{stage, applies, why}]
  approval: {owner_needed, because, review_needed, without_owner}
```

```diff
 merge verdict (typed route)
-  if changes allowed and gate at head
-    GateAndReview -> needs clean review
-    GateOnly      -> allowed
+  facts = {one_way, named_folders, gate, review}
+  answer = rules::answer(project settings, ticket, facts)
+  answer.approval.without_owner -> GateAndReview | GateOnly | refused
```

- `crates/docket-core/src/rules.rs`: the function. `Settings::template` gives the three templates, equal to today's three project types. A fact that doesn't exist yet matches no rule; a fact that can't be read counts as a match.
- The merge verdict and `repo review-routing` read it. Go selection, design pick, try-it and dispatch's stage routing keep their code for now; later n0r tickets move them.
- New read-only command `docket repo rules <ticket> [--pull <url>] [--json]`.

Tickets: docket-n0r.1

## Try it

```
docket repo rules docket-n0r.1
```

You should see the ticket's project type (production), each stage with "applies" or "skipped" and the setting that decided it, and "Owner's Approve: needed". Run it in form-engine with one of its tickets to see a prototyping project, where merge approval is skipped.

## Evidence

- Baseline `crates/docket-core/tests/fixtures/rules-baseline.txt`, committed before any change: 216 merge verdicts (3 types × 6 prior approvals × 3 gate states × 2 review states × 2 change states) and the stage routes for a visual and a non-visual ticket. `todays_answers_are_unchanged` passes before and after.
- `rules::tests` (19): templates give today's answers, every setting, unreadable counts as a match, not-yet is not a match, strictest rule wins, JSON shape. CLI: `repo_rules_agrees_with_review_routing_for_each_type`, `repo_rules_has_no_answer_when_the_type_cannot_be_read`.
- verify-merge on this branch: 79 receipt cases and 5 carry cases with 0 mismatches; 441 file sets and 137 command checks with 0 discrepancies; Python, shell and Pi guards switched.
- Not run: `--pull` against a live pull request. It shares the code path of `docket pull show`.

Where the spec and today's code disagree, today's code is kept (for example, a prototyping project's visual review does not gate its merge). The build report lists all five.

## Merge Danger

**Door:** two-way

The merge verdict now goes through the new function, but every saved answer is unchanged and the merge guards agree.

**Blast Radius:** merge-verdict

A wrong answer here would change what merges without the owner's Approve. The baseline and verify-merge cover that.

🤖 Generated with [Claude Code](https://claude.com/claude-code)
