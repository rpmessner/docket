## Summary

Tickets: docket-p9m.19.12
Design: None: nothing a user sees changes.

With collision enforcement on, a finished build stops blocking other builds. Before, a retired design round or a closed ticket kept its started claim forever. A later build on the same files then waited while slots were free. A work project on the Mac had six approved tickets stuck this way.

```diff
 started claim on a target
-  released only on a PR handoff, or a final `end` with reason exactly "retired without a pull request"
+  released when (ticket closed  or  loop records a retire: "Retiring design tip", or a final `end` with retire evidence)
+    and the build is gone: no original worktree or branch, no live terminal, no unresolved pull request
+    and its last Started is in the wait-journal prefix read before Git   # an old absence read can't release a newer start
   an archived design branch is not a live build branch
   unavailable evidence -> keep the claim
 new starts, builds after a design pick, grant revalidation: same rule
```

Two CLI files (`slots.rs`, `slots/poll.rs`) pass the journal position into core. No launcher JSON field changes.

## Evidence

- **Before:**
  - A retired design round left two slots free and granted neither a new start nor a build after a pick.
  - A closed ticket stayed blocked after its merged pull request reached the target.
  - A detached worktree was released too early under the old rule.
  - A stale reader granted an overlapping ticket over a newer start (`an_old_retire_cannot_release_a_newer_start`).
- **After:**
  - All four are fixed, and the 66 slot tests pass.
  - Fixtures keep the claim for an open pull request, a merge not yet in the target, a local branch, a still-live stopped terminal, and an open ticket with no retire marker.
  - A ticket never appears among its own blockers (a guard; it passed before too).
- **Collision check:** passes. Seeded checks caught simultaneous overlapping grants, early release of a stopped build, and redemption with the wrong grant ID.
- **Not verified:** the Mac's stuck project. After install, the Mac checks session compares its six waiting tickets with their earlier verdicts. Older open rounds with neither retire marker keep their claims and need a dispatch backfill.

## Merge Danger

**Door:** two-way

**Blast Radius:** slot-grants

Releasing too early would let two builds edit the same files. The release needs the build gone and the journal order checked, and fails closed on missing evidence.

🤖 Generated with [Claude Code](https://claude.com/claude-code)
