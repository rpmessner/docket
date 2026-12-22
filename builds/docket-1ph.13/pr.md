## Summary

On the Mac, with Docket opened from the Dock or Finder, **Ask about this** finds Herdr and brings the chat forward, instead of saying it could not focus the chat.

```diff
 issue chat focus, machine Focus, paired focus
-  run bare `herdr-app` (not on the PATH of an app opened from the Dock)
+  resolve `herdr-app` through docket_platform::herdr::desktop_path(), as coordinator Start does
+  a missing executable is reported as missing, not as "Could not focus the chat"
```

Tickets: docket-1ph.13

## Try it

On the Mac, after install: open Docket from the Dock, not a terminal. With Herdr open, choose **Ask about this** on a question. Herdr comes to the front with that chat selected, and Docket shows no focus error. With Herdr closed, you still see "Could not focus the chat. Open Herdr and try again."

## Evidence

- **Before:** with `PATH=/usr/bin:/bin` and `herdr-app` only in a desktop search folder, the window's focus runner returned "Could not focus the chat. Open Herdr and try again."
- **After:** the same runner focuses the chat. With an empty search folder, it reports the missing executable.
- Both tests failed first, and all 11 focused tests pass. The full gate passed on the merge with main (`builds/docket-1ph.13/report-r3.md`).
- Not verified: the Dock launch on the Mac. The work_mac checks session will try it after install.

## Merge Danger

**Door:** two-way

**Blast Radius:** focus

Only how the window finds `herdr-app` changes. Targets, retries and Linux behavior stay the same.

🤖 Generated with [Claude Code](https://claude.com/claude-code)
