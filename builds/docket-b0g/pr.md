## Summary

The slot reader now takes docket's data folder as an input, so the window's slot tests read their own scratch folder, not the machine's. Before, while a live foreman held `connect.lock` in the real data folder, seven `slots::window` tests failed.

```diff
 Machine::read_with(source: Read { … })
-  history: machine_history()            # real data dir
-  connect::connected()                  # real connect.lock
-  connect::Ledger::read()               # real ledger
+  data_dir: docket_platform::data_dir() # tests pass a scratch folder
+  History::new(&data_dir)
+  connect::connected_in(&data_dir)
+  connect::Ledger::read_in(&data_dir)
+  first::List::read_settled(&data_dir, …)
```

Production reads the same folder as before. A new test holds a scratch `connect.lock` and shows the window read grants nothing while it's held, then grants once it's released.

Tickets: docket-b0g

This build began as a foreman run in the second trial. Foreman's agents wrote 9c61c05c. After the trial stopped, the owner asked the docket coordinator to finish it. The coordinator's commit on top fixes three lint findings the first commit added: a disallowed `Result::ok`, a function one line over the limit, and an empty-check assert.

## Evidence

No visible change: nothing to try in the window.

- `cargo test -p docket-cli`, run while another process holds an exclusive lock on a private `connect.lock` (`XDG_DATA_HOME` set to that private folder): all pass, including the seven `slots::window` tests that failed under a live foreman.
- `cargo fmt --check` passes. `cargo clippy -p docket-cli --all-targets -D warnings` gives only main's known Rust 1.101 finding (`bufreader_stdin` in connect.rs, fixed by docket-cc1).

## Merge Danger

**Door:** two-way. An internal refactor of how the slot read finds its data folder.

**Blast Radius:** small. Build slots and capacity read the same files as before; only the code path that finds them changed.

🤖 Generated with [Claude Code](https://claude.com/claude-code)
