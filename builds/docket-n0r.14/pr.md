## Summary

```diff
 docket pull show URL --json
   allow: owner receipt | carried approval | typed approval | settings_allowed
+  then refuse  approved: false, reason: "review_skipped"  when
+    the pull's ticket build logged  skipped review, value=risky
+    and no review pass covers the live head
+    and docket's rules say Review applies at the pull request
+  unreadable stage log, settings, ticket or rules -> refuse
```

Tickets: docket-n0r.14

Review can be skipped at publish when settings say a ticket isn't risky; if the pull request turns out risky after all, review must run before it merges. skills sk-04s.10 adds that check in `closeout.py`; this adds the same rule to docket's merge guard, so the dotfiles and pi merge guards (which read `docket pull show`) refuse too (dotfiles dot-3fl waits on it). **The owner's Approve at the pinned head does not override this refusal**, here or in skills: review has to run, or stop applying, first.

- `docket-core/src/pull/review_skip.rs`: a pure `judge` over the stage log and rule facts.
- A review pass is a passing check or review entry at the head, or the coordinator's review start at that head while the stage is still review or try-it, as skills' `reviewed_head` reads it.
- The JSON keeps its six keys; `review_skipped` is a new reason, and readers that treat unknown reasons as not approved stay safe.

## Evidence

- **Before:** an owner receipt at the head gave `owner_approved` even after a risky skip.
- **After:** core `pull/review_skip/tests.rs` (5 tests); CLI `tests/receipt.rs`: `a_review_skipped_as_risky_refuses_when_review_applies_at_the_pull_request` (owner receipt at the head gives `review_skipped`), `a_review_that_ran_or_does_not_apply_still_merges` (a pass at the head, no skip, a `never` value, or a prototyping project with a non-visual ticket gives `owner_approved`; a pass at another head stays refused), `an_unreadable_stage_log_or_rules_answer_refuses_a_review_skip`. verify-merge adds `followed-review-ran` and `followed-review-skipped` (followed cases 7 to 9; 0 mismatches across the linked and records models, 79 receipt cases and 441 file sets). Gates: `scripts/gate.sh`, the verify-merge unit tests and `verify-merge.py` against the dotfiles hooks and pi house-guard.

Nothing to try by hand: it needs a pull request whose review was skipped as risky.

## Merge Danger

**Door:** two-way

**Blast Radius:** medium

It changes when merges are allowed: a pull with a risky skip and no review at the head is refused even with the owner's Approve. A ticket without "Visual change: No" counts as visual, so review applies there (the cautious side). Settings are read from the project's type, not a followed copy; no project follows settings yet. Until sk-04s.10 merges, the two checks match by reading, not by a shared test.

🤖 Generated with [Claude Code](https://claude.com/claude-code)
