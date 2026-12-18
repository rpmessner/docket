## Summary

Tickets: docket-nm3
Design: None: nothing a user sees changes.

On the Mac, Cmd-Q, Cmd-W, Cmd-H and Cmd-M now work whatever holds focus.

The Mac menu wasn't the cause. In the pinned gpui, Command keys reach the window's normal key dispatch, the same way keys do on Linux. That dispatch runs only along the focused element's path. When the focused element wasn't drawn in the last frame, the path is just the window root, so the shell's `window_key` never ran. Clicking a project's "needs you" badge leaves focus in that state. The remote-machine screen never attached `window_key` at all.

```text
app start
  Shell::bind_shortcuts(cx)
    cx.intercept_keystrokes            # runs before focus-path dispatch
      shortcuts table (one table)      # Close, Quit, + Hide (Cmd-H), Minimize (Cmd-M)
        WindowOps                      # remove_window / quit / hide / minimize; tests stand in
window_key
  only swallows window shortcuts       # gpui still hands an intercepted key to the first listener
```

No app menu is added, so nothing new appears in the Mac menu bar. Linux Ctrl keys are unchanged.

## Evidence

- **Before:** at base, with the Command key map on Linux, click "needs you beta". The focused handle is no longer drawn, and Cmd-Q goes unhandled; `window_key` is never called.
- **After:** `command_window_shortcuts_work_when_the_focused_element_is_gone` takes that same path. Cmd-H, Cmd-M, Cmd-Q and Cmd-W each act once, and the window closes. The test fails with the interceptor removed.
- `control_keys_do_not_close_or_quit`: Ctrl-Q, Ctrl-W, Ctrl-H and Ctrl-M do nothing (Linux unchanged).
- The existing Command editing, history, remote-machine and close/quit-from-search tests pass.
- Full gate passed at 72371179.

**Not verified:** the Mac build wasn't compiled here; the Metal toolchain needs Xcode. The diff has no Mac-only code. The Mac check runs on work_mac at this pull request's head before merge.

## Merge Danger

**Door:** two-way

**Blast Radius:** keyboard. One app-wide interceptor checks each keystroke against the shortcut table. Only Close, Quit, Hide and Minimize are taken from it.

🤖 Generated with [Claude Code](https://claude.com/claude-code)
