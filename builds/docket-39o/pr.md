## Summary

Tickets: docket-39o
Design: None: nothing a user sees changes.

`docket ui state` and `docket install-receipt publish` work against the running window again, however much is on screen. Since the window's state passed 16 KB, both failed with "missing or too long window message", and the install receipt has been stuck at generation 58.

```diff
 window control protocol
   request header: unchanged, including its 16 KB limit
-  State / Send reply: one JSON header line, capped at 16 KB
+  State / Send reply (v2): short header with the byte length, then the JSON body
   PNG / JSONL replies: unchanged
 older CLI, newer window: inline state when it fits, otherwise "update the CLI"
 newer CLI, older window: "relaunch the window"; never a silent retry
```

The reader now tells an empty connection, an unterminated header and an oversized header apart, instead of giving one error for all three.

## Evidence

Private headless Sway, scratch repo with 1,500 deferred tickets, scratch install receipt at generation 58:

- **Before:** the installed binary at 40833877 failed `ui state` and `install-receipt publish` with `missing or too long window message` (exit 2).
- **After:** `ui state` returns 23,729 bytes with all 1,500 IDs, `source_sha` and PID, and `ui send graph` returns 23,724 bytes. `install-receipt publish` advanced the receipt to generation 59, and reading it back returned the same receipt.
- **Mixed versions:** both directions fail with `window control protocol version mismatch` and the right advice, and neither advances the receipt.
- `returns_the_entire_large_window_state` failed with the EOF error before the fix. 8 window-address and install-receipt tests and 6 wire tests pass. The socket-selection test from 663's one-off gate failure passed 100 runs in a row; its cause wasn't found, but the three errors are now separate.
- Gate `nice -n 19 env CARGO_BUILD_JOBS=3 RUST_TEST_THREADS=3 scripts/gate.sh` exit 0 at c71d57e6 on base 40833877.
- **Not verified:** your window and the Mac. After merge, install and relaunch the window together, because an old window refuses a new CLI's state request.

## Merge Danger

**Door:** two-way

**Blast Radius:** window-control

The install step and tests read window state. Installing without relaunching the window gives a clear version error until the relaunch.

🤖 Generated with [Claude Code](https://claude.com/claude-code)
