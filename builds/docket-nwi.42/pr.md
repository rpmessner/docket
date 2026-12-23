## Summary

Docket now finds a build whose `loop.md` gives its folders as `~/...`. Its coordinator gets its notices, and its files count for collisions, the same as with a full path.

```diff
 read_loop_at(path)
   record = parse(text)
+  for Worktree, Brief, Report:
+    if the value is "~" or starts with "~/":
+      expand to the home folder; keep as written if no absolute home is known
   return record
```

The skills repo's change that writes home-relative paths (sk-cez) is held on this. Absolute paths, other relative paths and `~user/` stay as written, and docket never rewrites `loop.md`.

Tickets: docket-nwi.42

## Evidence

- **Before:** on `main`, the notices test routed a `~/x` build to the repo coordinator (`t2`) instead of its launcher (`t1`). The collision test found no claim for the home-relative worktree, and the reader returned the literal `~/x`.
- **After:** `cargo test -p docket-core --lib -- a_home_relative doc::loop_record` passes all 13 tests. They cover notice routing, collision attribution on a real Git worktree, full paths, bare `~`, unsupported tilde forms, unchanged file bytes, and the no-home fallback.
- **Gate:** passed at `529a2b1c`.

Nothing to try by hand: this only matters once dispatch starts writing `~/` paths.

## Merge Danger

**Door:** two-way

**Blast Radius:** small

Only the three path values change when they start with `~`. JSON field names and types are the same.

🤖 Generated with [Claude Code](https://claude.com/claude-code)
