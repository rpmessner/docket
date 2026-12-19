## Summary

Tickets: docket-to0
Design: None: nothing a user sees changes.

Docket stops depending on foreman's names. It reads its own project registry, takes its own write lock and uses its own author variable, and keeps foreman's names as fallbacks until docket-m5x removes them.

```diff
 project registry
-  ~/.config/foreman/foreman.toml (FOREMAN_CONFIG_DIR)
+  ~/.config/docket/projects.toml (DOCKET_CONFIG_DIR; follows XDG_CONFIG_HOME like config.toml)
+  fallback: foreman's file, with one notice per process naming where to copy it
+  both present and different: docket's wins, one notice; foreman's is compared, never parsed
 write lock
-  .foreman-write-lock
+  .docket-write-lock, then .foreman-write-lock (released in reverse), so old docket and foreman still block
 note author
-  --actor, FOREMAN_ACTOR, user
+  --actor, DOCKET_ACTOR, FOREMAN_ACTOR, user
```

Nothing ever writes to foreman's path. The window's "Another write has locked this repo" message recognises either lock.

## Evidence

- **Registry cases:**
  - only foreman's file works, with exactly one notice;
  - identical copies give no notice;
  - different copies: docket's prefix wins, with one notice;
  - a broken foreman file is ignored;
  - with the foreman folder removed, it works with no notice;
  - a file where the config folder should be falls back.

  Foreman's file stays byte for byte unchanged.
- **Locks:** holding either lock alone blocks a new writer, a refusal leaves no lock behind, and a later write releases both.
- **Author:** plain, `FOREMAN_ACTOR` only, and both set.
- **Real machine, read-only:** `docket doc path brief sk-abc` printed the one copy notice and resolved the skills brief. Nothing was written.
- **Gate:** the full gate is recorded with closeout.

## Merge Danger

**Door:** two-way

**Blast Radius:** project registry

- **Until the copy:** until `~/.config/foreman/foreman.toml` is copied to `~/.config/docket/projects.toml`, commands that read the registry print one notice on stderr. Stdout and JSON are unchanged. The coordinator copies it on this machine after merge; on work_mac the owner does the same, including `foreman.local.toml` to `projects.local.toml` if it exists there.
- **Stale locks:** a crash mid-write now leaves two lock directories instead of one.
- **Follow-up:** docket-m5x drops the fallbacks once foreman is retired (skills sk-k6c).

🤖 Generated with [Claude Code](https://claude.com/claude-code)
