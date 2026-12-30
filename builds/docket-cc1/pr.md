## Summary

The full gate passes on Rust 1.101.0 again. Main's clippy had ten findings from new lints: eight from the toolchain update, and two more that arrived with #696. This clears all of them without changing behaviour.

```diff
 config.rs, herdr.rs, slots/history.rs, backlog.rs, menu/popup.rs
-  mod tests { … }      # in the middle of the file   (items_after_test_module)
-  more items …
+  more items …
+  mod tests { … }      # moved to the end, unchanged
 pulls/images/queue.rs (test)
-  Box::pin(turn(…))
+  std::pin::pin!(turn(…))                              (unnecessary_box_pin)
 connect.rs
-  BufReader::new(io::stdin().lock())
+  io::stdin().lock()   # StdinLock is already buffered  (bufreader_stdin)
 tests/window_address.rs
-  String::from_utf8_lossy(&out)
+  std::str::from_utf8(&out).expect(…)
```

Most of the line count is test modules moving to the end of their files, with no changes inside them.

Tickets: docket-cc1

## Evidence

Nothing to try: no behaviour or look changes.

- On main e3564807 merged in, `scripts/gate.sh` passes completely on Rust 1.101.0: clippy, 1,254 tests, cargo-deny including advisories, lint floor, text guard and script tests.
- Before this branch, main's gate stopped at clippy.

## Merge Danger

**Door:** two-way.

**Blast Radius:** small. Test placement, two test-only pins, and the stdin reader foreman's connection uses, which `StdinLock` already buffers.

🤖 Generated with [Claude Code](https://claude.com/claude-code)
