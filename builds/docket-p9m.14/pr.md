## Summary

Tickets: docket-p9m.14
Design: None: nothing a user sees changes.

A repo-local check, `verify-carry`, that a pull request head reads `approval_carried` only when every link of its chain is a clean merge of base-branch commits into an owner-approved head.

```text
.agents/skills/verify-carry/
  SKILL.md          invariant, bounds, sync commit, negative control
  verify-carry.sh   runs the model, the real Git carry tests and the CLI receipt tests
crates/docket-core/tests/carry_model.rs
  real carry() over generated graphs:
    8,421 chains of up to 3 links
    38,091 length-65 cases (each approval distance, each single fault position)
    150 visual path cases
```

Product code is unchanged. The first session found a real hole: a system Git attributes file (`merge=union`) made a conflicting re-merge come out clean, so the carry allowed it. p9m.18 (#427) already closed it; the check now covers that case and confirms it reads `Stale` / `Conflict`.

## Evidence

- **Negative control:** with the tree-mismatch check removed, the model's one-link trace expected no carry and got `Ok("H1")`, and the Git case `a_merge_with_one_extra_edit_is_stale` failed (exit 101).
  **Restored:** 3 model tests, 14 Git carry tests and 27 CLI receipt tests pass, including the system-attributes fixture under Bubblewrap.
- Gates exit 0 at 6e174e42 on base 9d4c274f: `nice -n 19 env CARGO_BUILD_JOBS=3 RUST_TEST_THREADS=3 scripts/gate.sh` and `timeout 600 bash .agents/skills/verify-carry/verify-carry.sh`.
- Bounds: it doesn't exhaust arbitrary Git histories or multiple faults on long chains (see SKILL.md). After #429 (p9m.15) merges, the GitHub base-ref read adds a condition the model treats as necessary-not-sufficient; SKILL.md says how to extend it.

## Merge Danger

**Door:** two-way

**Blast Radius:** tests only

Adds a skill and tests; nothing that ships changes.

🤖 Generated with [Claude Code](https://claude.com/claude-code)
