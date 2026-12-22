## Summary

With collision enforcement on, a ticket whose Touches lists no paths can now start when nothing else that edits files is in flight on its target, as spec decision 3 says. Until it finishes, its unknown footprint blocks every other file-editing ticket on that target.

```diff
 admission, grant revalidation, collision waits
-  only CollisionVerdict::Clear admits   # a lone unknown footprint waited forever
+  CollisionVerdict::admits()            # Clear, or an unknown candidate alone on its target
```

One predicate on `CollisionVerdict` now drives admission, revalidation and collision waits. The formal check requires the lone unknown to be granted, and gap 1 leaves the verify-collisions known-gaps list.

Tickets: docket-p9m.19.10

## Evidence

- **Before:** `an_unknown_footprint_serializes` failed with `never reached UnknownGranted`. The focused tests showed no grant for the lone unknown ticket.
- **After:** the five model tests pass over 8,829 states, and they reach `UnknownGranted`. The focused tests cover a grant and redemption alone, waiting behind disjoint work, and exclusion in the same read.
- **Seeded checks:** three planted mutations were each caught, then restored.
- `verify-collisions.sh` and the full gate passed at `0b2709ea`. There is nothing to try by hand: the case needs a ticket with no paths and an idle target, which the tests reproduce.

## Merge Danger

**Door:** two-way

**Blast Radius:** slots

Admission changes for every project under collision enforcement. A pathless ticket that used to wait forever now starts alone and blocks the target's other file-editing work while it runs.

🤖 Generated with [Claude Code](https://claude.com/claude-code)
