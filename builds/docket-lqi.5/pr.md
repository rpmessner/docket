## Summary

Tickets: docket-lqi.5

Design: None: nothing a user sees changes.

Slice D of the macOS window (M5): open Docket.app from the Dock, with the `docket` command from the same build.

```diff
 docket ui --machine NAME          (Linux and macOS)
-  read NAME as a command → "unknown command"
+  read as the documented option; an open window is told to switch, and focus is refused with a reason
 Docket.app with no arguments
+  opens the window; with arguments it is the ordinary docket command (help and verbs unchanged)
 starting when a window is already open (macOS)
+  bring that exact process forward and check it is frontmost; otherwise say it is already open
 scripts/mac/install.sh
+  one locked build → ~/Applications/Docket.app and ~/.cargo/bin/docket
+  signs locally, checks both versions, prints the commit and both paths
 scripts/mac/check-launch.sh
+  your check on the Mac: installs, races two starts, Dock reopen after minimize, ends RESULT: PASS or FAIL
```

**Changes Linux too:** the first commit (`ab8bfb0`) fixes `docket ui --machine NAME`, which never worked on either system. A test failed with "unknown command" before it and passes after; every other `ui` option behaves as before.

## Try it

After this is merged, on the Mac. Two warnings first:
- **Pull dotfiles on the Mac before this.** The check installs this branch's `docket` over `~/.cargo/bin/docket` there, and this `docket` includes the "your own requests start approved" form. The Mac's guard covers that form only once dotfiles is pulled.
- **It replaces the Mac's `docket`** with this build, which is also what the far coordinator there will run from then on.

Then quit Docket, and in the docket checkout type `git pull`, then `scripts/mac/check-launch.sh`. Follow its prompts (press Return when Graph appears; minimize, wait two seconds, click Docket in the Dock) and report the last line. I will file this as a step with those commands.

## Evidence

- Mac code cross-checked here with warnings denied: `cargo check` and Clippy for `docket-cli` and `docket-platform` on `aarch64-apple-darwin`, including the focus code. The window itself cannot be compiled for the Mac on this machine.
- Installer tests: repeat installs, paths with spaces, refusal of linked or unmanaged destinations, and the old command restored when signing fails.
- `scripts/gate.sh` exited 0: 977 Rust tests passed.
- GitHub's full macOS run on this branch: https://github.com/rpmessner/docket/actions/runs/49948293427. I will not merge until it passes.

**Not verified:** the installed app's behaviour on a real Mac (the check above). If the installer is interrupted between replacing the app and the command, rerun it.

## Merge Danger

**Door:** two-way

**Blast Radius:** launch

Changes how `docket ui` reads its arguments on both systems, and adds an installer that replaces the Mac's `docket` command when you run it.

🤖 Generated with [Claude Code](https://claude.com/claude-code)
