## Summary

Tickets: docket-p9m.18
Design: none; nothing a user sees changes.

A carried approval no longer depends on the machine's Git settings. Found by docket-p9m.14's check: one line in the system gitattributes (`a.txt merge=union`) made a conflicting re-merge come out clean, so docket called the approval carried instead of stale (merge-strategy decision 9).

```diff
 carry check git commands (object lookup, base lookup, scratch merge)
+  GIT_CONFIG_NOSYSTEM=1
+  GIT_ATTR_NOSYSTEM=1
   empty global config, empty core.attributesFile, no repository attributes   (unchanged)
```

## Evidence

- **Before:** `carry::a_system_attribute_does_not_make_a_default_conflict_carry` puts `a.txt merge=union` at Git's real system attributes path in a private `/etc` (Bubblewrap). A plain `git merge` succeeds there, and the verdict was `Ok(Carried { … })` (exit 101).
  **After:** the same test returns `Stale` with `NoCarry::Conflict`. All 14 carry tests pass, including repository attributes, merge chains and linked checkouts.
- Gate `nice -n 19 env CARGO_BUILD_JOBS=3 RUST_TEST_THREADS=3 scripts/gate.sh` exit 0 at 161a796a on base 793ad202.
- Nothing to try by hand: the change only shows on a machine with system Git attributes. The new test needs Linux with Bubblewrap.

## Merge Danger

**Door:** two-way

Reverting restores the old environment; no records or formats change.

**Blast Radius:** approvals

Only the Git environment of the carry check. It can only make a carry stricter, never looser.

🤖 Generated with [Claude Code](https://claude.com/claude-code)
