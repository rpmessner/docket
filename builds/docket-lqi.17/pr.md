## Summary

Tickets: docket-lqi.17

Design: None: nothing a user sees changes.

On macOS, docket's normal desktop alerts now go to Notification Center under the installed Docket.app's identity, with or without Herdr. Before, the window printed "desktop notifications … are unavailable on macOS".

```text
existing alert rules (unchanged)
  -> background worker
  -> running as Docket.app (bundle id org.docketapp.Docket)?
       no  -> today's unavailable message; never asks for permission
       yes -> ask once; denied -> one notice in the window, no further sends this session
              granted -> Notification Center (same text as Linux alerts; deduplicated as today)
```

The permission state machine is declared as a table with a test. Native calls stay in `docket-platform`.

## Evidence

- Before: after a denial, two questions made two attempts and the failure only reached stderr. After: one attempt and one window notice.
- Four desktop-alert tests pass with Herdr absent (`PATH=/usr/bin:/bin`); three fake Notification Center tests pass, including the unbundled binary refusing before any permission request.
- `scripts/gate.sh` exited 0.
- GitHub's full macOS run on this branch: success (https://github.com/rpmessner/docket/actions/runs/49972316775).
- The docket coordinator on work_mac ran both notification test suites there from this branch: 4 of 4 each, no permission prompt, nothing installed.
- Not yet seen: a real alert in Notification Center. The first real alert asks the owner to Allow; that is his one hand step after this merges and the Mac app is updated.

## Merge Danger

**Door:** two-way (macOS keeps its own permission choice)

**Blast Radius:** macOS desktop alerts

🤖 Generated with [Claude Code](https://claude.com/claude-code)
