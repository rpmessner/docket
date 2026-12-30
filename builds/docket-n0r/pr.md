## Summary

The project-settings epic (docket-n0r) is closed, so the README now explains settings for a reader: what they are, where to change them, and how stricter and looser changes apply.

```diff
 ## Configure
   ...
+  ### Project settings
+    template + what differs; Projects menu → Settings, or docket settings
+    show · change · preview · save --why · history
+    stricter now, looser for later builds; merge takes the stricter of the build's copy and today's
+    connect / sync to the private repository; local exceptions; last-good-copy fallback
   ### Keep design pictures local
```


## Evidence

Docs only, so there's nothing to run. Each command form was checked against `docket settings <command> --help` on the installed docket (a395423d). The Settings entry was checked against the Projects-menu tests in `crates/docket-window/src/input_tests/projects/`.

## Merge Danger

**Door:** two-way

**Blast Radius:** docs

🤖 Generated with [Claude Code](https://claude.com/claude-code)
