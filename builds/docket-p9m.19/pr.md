## Summary

Tickets: docket-p9m.19
Design: None: nothing a user sees changes.

Spec only: collision checks before a build slot, approved by the owner in docket-q-18b3fc71b94b6f2b. No product code changes.

```text
docs/specs/
  collision.md            the contract: compare files per repo and target branch, wait only on exact overlap,
                          hold paths past the end of a turn, let existing overlaps finish one at a time,
                          check and claim inside the machine lock, measure for a week before enforcing
  collision.design.md     data, the slot lifecycle with "Launch in flight", flows and the formal property
notes/
  2026-12-20-research-collision-history.md   the send-back and tip-merge history the spec is based on
```

Owner decisions, from docket-q-08be76df02848ce2 (all three as recommended):
- Wait on an exact file overlap, never on a shared area name alone.
- Rounds on pull requests that already overlap finish one at a time.
- Score for a week without changing grants, then review before an enforced week.

## Evidence

- History: 26 conflict send-backs by the p9m.7 cut in docket and 12 more in skills since; 68% of docket merges needed a tip merge. The replay names a handful of shared files, not whole areas.
- The design pack's statechart model cases pass, including a redeemed launch in flight kept distinct from the existing idle-turn Starting state.
- Only the three planning documents change against the work branch at 671c40a0; `git diff --check` passes.
- Gate `nice -n 19 env CARGO_BUILD_JOBS=3 RUST_TEST_THREADS=3 scripts/gate.sh` exit 0 at dcd8c030 on base 671c40a0.
- Nothing to try: it's a spec. The ticket breakdown goes to the owner separately before anything is filed.

## Merge Danger

**Door:** two-way

**Blast Radius:** docs

Docs only. Grants don't change until the build tickets land and the owner approves the enforced week.

🤖 Generated with [Claude Code](https://claude.com/claude-code)
