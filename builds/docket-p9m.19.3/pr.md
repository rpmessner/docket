## Summary

A formal check of the collision grant and handoff rules: an exhaustive search through the real `read_with_collisions`, plus a `verify-collisions` skill that tells the next agent how to run it and read a failure.

```diff
 crates/docket-core/src/slots/
 ├── reading.rs                     # +#[cfg(test)] mod collision_model
 └── reading/
+    └── collision_model.rs         # breadth-first search, real slot read, modelled world
 .agents/skills/
+└── verify-collisions/             # SKILL.md + verify-collisions.sh
 .claude/skills/
+└── verify-collisions -> ../../.agents/skills/verify-collisions
```

```text
every order of: reads (window, docket capacity, slow capacity) · slot redeem · launch-failed
                terminal open/turn/close · edit/commit · PR open/merge/land/close · discard · forge outage · clock
after each step:
  exclusion   no ticket holds a grant/launch/build while an overlapping ticket has work in flight
              (grant, build, dirty or unpublished worktree, open PR, merged PR not in the tip)
  redemption  a redeemed line is the job's live grant, the launcher's own ID, once
```

Tickets: docket-p9m.19.3

No product code changes. Two known gaps are pinned rather than fixed:

1. An unknown footprint (prose-only Touches) is never granted under enforcement: `AdmissionGrant::checked` requires `Clear`, while spec decision 3 lets an unknown candidate start alone.
2. A launcher that reports `launch-failed` after its terminal ran, edited and closed unobserved, combined with a `docket capacity` whose Git evidence predates those edits, grants an overlapping ticket. Fresh evidence still blocks it.

## Try it

```sh
timeout 900 bash .agents/skills/verify-collisions/verify-collisions.sh
```

You should see 8 tests pass in about 4–5 minutes after the release build. `scripts/gate.sh` runs the smallest search (~6 s, debug).

## Evidence

- **Before:** no check of the grant and handoff rules beyond fixture tests.
  **After:** all 8 searches pass at this head: 2,879 to 424,481 states each, every milestone reached (grant after landing, after discard, second redeem refused, launch-failed accepted, disjoint tickets together), projection audited.
- Seeded bugs in `reading.rs`, each caught, then restored to a clean `git diff`:
  - `offer_checked` skips the in-read claim → `docket-1 holds a grant while docket-2 holds a grant` after one read.
  - `claims` drops a stopped build's claim (`active || transferred`) → `docket-2 holds a grant while docket-1 has uncommitted edits` after 7 steps.
  - `act` ignores the grant ID → `a launcher holding grant Some(5) for docket-1 redeemed grant Some(14)` after 8 steps.
- `cargo clippy -p docket-core --all-targets --all-features` with warnings denied: clean.

## Merge Danger

**Door:** two-way

Test-only code and a skill; nothing in the shipped binary changes.

**Blast Radius:** Gate

Adds ~6 s to `cargo test --workspace`. The pinned state counts will fail the gate copy when admission, claims or the lifecycle change; the skill says how to update them.

🤖 Generated with [Claude Code](https://claude.com/claude-code)
