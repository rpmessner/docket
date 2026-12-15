## Summary

Tickets: docket-lqi.3

On macOS docket uses the same folders as on Linux (`~/.config`, `~/.local/share`, `~/.local/state`, or the XDG variables when set), and when no runtime folder is set it uses a private per-user folder from the system instead of failing. Approvals and requests survive a restart.

```text
runtime folder
  Linux    XDG_RUNTIME_DIR must be set and absolute (unchanged)
  macOS    XDG_RUNTIME_DIR if set, else docket/ under the system's private per-user temporary folder
           refused when not owned by you, not mode 0700, relative, a link, or too long for the socket path
           a bad override is an error, never a silent fallback
config, data, state
  both     the XDG folders, falling back to ~/.config, ~/.local/share, ~/.local/state
```

## Try it

On the Mac, with no XDG variables set: start the window from a fresh shell, then run `docket ui state` from another shell. It finds the running window. Approve something, quit, start again: the approval is still there. The full isolated step is in the ticket's report.

## Evidence

- **Before:** on macOS with no runtime folder set, docket had nowhere to put its socket.
  **After:** tests on Linux drive the Darwin resolver through a path table (ownership, mode, links, length, bad overrides) and a restart test checks approvals and requests persist. `scripts/gate.sh` exited 0 on the branch merged with the current integration branch.

No pictures: nothing changes on Linux, and builds never capture a window on the Mac.

**Not verified:** nothing has run on a Mac at this head. The hosted Mac check runs when this batch reaches `main` or when started by hand; I start one full run after the Mac slices in this batch are merged. Hosted tests cannot show what you see on screen: that check is yours, on the Mac, and its exact step is in the ticket's report (`builds/docket-lqi.3/report-r2.md`, Try it).

## Merge Danger

**Door:** two-way

**Blast Radius:** small

Where docket keeps its files on macOS only. Linux paths and rules are unchanged.

🤖 Generated with [Claude Code](https://claude.com/claude-code)
