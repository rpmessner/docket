## Summary

Tickets: docket-7kz
Design: None: nothing a user sees changes.

The `window_address::only_live_sockets_count_and_selection_is_explicit` test stops failing under load. Test fixture only.

```diff
 test: retire fake window 18, then 'docket ui send graph' must pick the only live window (19)
-  drop the listener for 18
+  unlink 18.sock, then drop the listener
```

The cause: another test forking at the same moment can briefly inherit the listener's descriptor until its exec closes it. While that copy is open, 18.sock still accepts connections, so the CLI saw two live windows, refused as ambiguous, and closed both probe connections. The fake server on 19 then read EOF ("missing or too long window message"). Unlinking the socket path makes 18 unreachable however many descriptors remain. The client, timeouts, wire framing and reply limit (docket-39o) are unchanged.

## Evidence

- **Before:** an unchanged loop under load failed at iteration 62 with the gate's error; with CLI stderr added, iteration 77 showed `multiple windows; set DOCKET_WINDOW_PID to one of [19, 18]`. A deterministic version (a duplicate of the retired listener held open) failed the same way.
- **After:** the deterministic version passes with the duplicate still open; 500/500 and then 500/500 more loop iterations pass under the same load (three test threads plus three `yes` workers on one CPU); all 5 `window_address` tests pass.
- Gate `nice -n 19 env CARGO_BUILD_JOBS=3 RUST_TEST_THREADS=3 scripts/gate.sh` exit 0 at 63536ad6 on base 40833877.

## Merge Danger

**Door:** two-way

**Blast Radius:** tests

One test fixture.

🤖 Generated with [Claude Code](https://claude.com/claude-code)
