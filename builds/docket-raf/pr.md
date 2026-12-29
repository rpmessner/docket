## Summary

Tickets: docket-raf
Design: None: nothing a user sees changes.

`docket step create` refuses a step whose instruction opens with an update it never gives as an action, such as "On the other machine with docket updated, look at …". Such a step hid a prerequisite from the owner.

```diff
 Steps::create_with_details
   validate details, check image origin
+  if no --copy and no actions
+    and the opening clause is "with … updated/installed/upgraded"
+      or "after/once (you) update/install/upgrade …"
+    refuse: give the update as its own --action with --run, or --copy, or say nothing needs updating
   publish the step
```

The check runs only when a step is created. Existing steps still read and withdraw.

## Evidence

- **Before:** `creation_refuses_a_hidden_update_precondition` failed: the incident's exact instruction was saved as an owner step.
- **After:** it is refused with that message and nothing is saved. All 9 step tests pass, covering `--copy`, an update mentioned later in the text, and withdrawing an old step that would now be refused.
- **Command replay:** the installed CLI accepted the incident instruction in a scratch repo. The built one refused it (exit 2) and left no record, and it still saved a plain step and the corrected step with `--action`/`--run`/`--expect`.
- **Not verified:** the dispatch wrappers on the real repo.

## Merge Danger

**Door:** two-way

**Blast Radius:** owner-steps

A narrow phrase check at creation. A false refusal names the fix, and an owner step's other paths are unchanged.

🤖 Generated with [Claude Code](https://claude.com/claude-code)
