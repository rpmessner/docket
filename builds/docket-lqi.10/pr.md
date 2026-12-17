## Summary

Tickets: docket-lqi.10

Design: None: nothing a user sees changes.

Started from the Dock, docket on macOS gets a stripped PATH without Homebrew, so `git` and `gh` from Homebrew were not found and the pull request list could not load. Only the forge child's environment changes:

```text
macOS forge child (git, gh) PATH
  inherited entries, in order
  + /opt/homebrew/bin, /usr/local/bin   if missing
  (PATH unset -> /usr/bin:/bin:/usr/sbin:/sbin first)
  deduplicated; no login shell; the docket process's own PATH is untouched
```

Recorded under M9 in `docs/specs/macos.md`. Tracked-remote selection and result bounds are unchanged; missing tools, signed-out `gh` and timeouts each show their existing clear state.

## Evidence

- Before: the fake Dock-launch test failed with `NotFound`. After: it passes, with five checkout tests and eleven pull tests; a second run with a stripped test runner passed too.
- `scripts/gate.sh` exited 0.
- GitHub's full macOS run on this branch: success (https://github.com/rpmessner/docket/actions/runs/49971226171).
- A real Dock launch reading pulls on work_mac waits for a real project there; noted on docket-lqi.

## Merge Danger

**Door:** two-way

**Blast Radius:** macOS pull reads

🤖 Generated with [Claude Code](https://claude.com/claude-code)
