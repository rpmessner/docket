## Summary

Main's no-desktop build, with warnings denied, fails at `connect/ledger.rs:140` since #689 merged. The #689 merge brought `Path` into scope in that file, so the fully written `std::path::Path` from #691 trips `unused_qualifications`. This uses the imported name.

```diff
     pub(super) fn end_disconnected(
         &mut self,
-        main: &std::path::Path,
+        main: &Path,
```

Tickets: docket-b0g

## Evidence

Nothing to try: no behaviour changes. The docket-tec merge round found the failure on main cb4a6a98. On this branch, `RUSTFLAGS='-D warnings' cargo build -p docket-cli --no-default-features --locked` builds.

## Merge Danger

**Door:** two-way.

**Blast Radius:** none. One type name.

🤖 Generated with [Claude Code](https://claude.com/claude-code)
