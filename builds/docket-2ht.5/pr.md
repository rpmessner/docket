## Summary

Tickets: docket-2ht.5

Design: None: nothing a user sees changes.

Each docket revision now declares exactly which skills and dotfiles files and capabilities it needs, per role. The updater stages and switches those together with docket, or waits.

```text
paired.json (versioned, at the repo root)
  skills / dotfiles: pinned commit (null for now) + files and capabilities per role
    viewer: no skills

updater stage (scripts/paired.py)
  read paired.json from the verified docket commit, not from HEAD
  copy the selected files from the pinned commits into the private generation
updater verify
  observed paths and capabilities match the generation?  else -> Retry / roll back
  fork mapping incompatible?                             -> Waiting for fork
  live guard incompatible with the new CLI?              -> Waiting for hook update
```

Both pins stay **null** until a joint trial with the skills and dotfiles coordinators fills them, so updates refuse to switch (fail closed). This is not a live rollout.

## Evidence

- **Before:** an update could switch docket while the skills or hooks it needs stayed on an older version.
- **After:** updater checks cover staging from pinned blobs despite a newer HEAD, the per-role selection, restore on rollback, and both waits. Review reproduced and fixed two gaps with regression tests: an incompatible fork mapping retried instead of waiting, and a nested source directory picked up same-named files.
- Coordinator synced to the tip (including enrollment, PR 325) and resolved one test-file conflict by keeping both test sets: 23 updater checks pass. `scripts/gate.sh` passed at 62073225.
- **Not verified:** real skills and dotfiles commits; that waits for the joint trial.

## Merge Danger

**Door:** two-way

**Blast Radius:** updater

Nothing runs automatically yet (the schedule is docket-2ht.3), and null pins refuse every switch.

🤖 Generated with [Claude Code](https://claude.com/claude-code)
