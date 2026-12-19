## Summary

Tickets: docket-5h3

Design: docket-5h3 docket-q-93b7dae0a03a4173 05e12d4ed421570ba30816e9fbc731408353de6b97f7b5a8ee6e3b97220b77c8 Warning line

Visual change: docket-5h3/warn658: narrow, Mac check failed and everything else green: a line in the warning colour, "mac failed · Does not block approval", with a link to the run, on the row and in the card. The card stays Ready and Approve is available.

Visual change: docket-5h3/warn1198: the same, wide.

Visual change: docket-5h3/both658: narrow, the Mac check and a required check both failed: a red "Blocks approval" line and the warning line, each with its link; the card is Failing with Send back for a fix.

Visual change: docket-5h3/both1198: the same, wide.

Visual change: docket-5h3/running658: narrow, Mac check still running: shown as running and not blocking; Approve is available.

Visual change: docket-5h3/running1198: the same, wide.

A failed Mac check now shows as a warning on the pull request card and no longer stops you approving. This builds your decision "Warn only" and your pick "Warning line". Before this, any failed check made the card Failing with no Approve, so a red Mac check would have blocked a batch into main.

```diff
 docket.toml (tracked, changed only by pull request)
+  advisory_checks = ["mac"]        exact check name; anything not listed blocks as before

 pull request card and row
   a required check failed     Failing, no Approve          + red line "NAME failed · Blocks approval" with a link
-  the Mac check failed        Failing, no Approve
+  the Mac check failed        status as if it had passed; warning line "mac failed · Does not block approval" with a link
+                              Approve available
+                              the coordinator is asked once to file a ticket; the card says so only when that was delivered
   Send back for a fix         lists required failures only
```

The merge guard and what counts as your approval are unchanged.

## Try it

This shows the next time the Mac check fails on a pull request into main: the card stays approvable and carries the warning line. Nothing to see on a pull request whose checks are all green.

## Evidence

Captured: eeeefc11849af2fe92570869cc8eb4d13b2c4b0b 22178a027b8d8aa9999e3c8364b50591bb6ec0bc

Offscreen renders of the built row (above) and open card (below) with made-up data. "Before" is the same data on the code before this change.

| Change | Before | After |
| --- | --- | --- |
| docket-5h3/warn658 | ![before](https://github.com/rpmessner/docket/blob/8e014d689c0b3ecf938c95b19ad73f0a4ba5aff9/docket-5h3/warn658/built-before.png?raw=true) | ![after](https://github.com/rpmessner/docket/blob/8e014d689c0b3ecf938c95b19ad73f0a4ba5aff9/docket-5h3/warn658/built-after.png?raw=true) |
| docket-5h3/warn1198 | ![before](https://github.com/rpmessner/docket/blob/8e014d689c0b3ecf938c95b19ad73f0a4ba5aff9/docket-5h3/warn1198/built-before.png?raw=true) | ![after](https://github.com/rpmessner/docket/blob/8e014d689c0b3ecf938c95b19ad73f0a4ba5aff9/docket-5h3/warn1198/built-after.png?raw=true) |
| docket-5h3/both658 | ![before](https://github.com/rpmessner/docket/blob/8e014d689c0b3ecf938c95b19ad73f0a4ba5aff9/docket-5h3/both658/built-before.png?raw=true) | ![after](https://github.com/rpmessner/docket/blob/8e014d689c0b3ecf938c95b19ad73f0a4ba5aff9/docket-5h3/both658/built-after.png?raw=true) |
| docket-5h3/both1198 | ![before](https://github.com/rpmessner/docket/blob/8e014d689c0b3ecf938c95b19ad73f0a4ba5aff9/docket-5h3/both1198/built-before.png?raw=true) | ![after](https://github.com/rpmessner/docket/blob/8e014d689c0b3ecf938c95b19ad73f0a4ba5aff9/docket-5h3/both1198/built-after.png?raw=true) |
| docket-5h3/running658 | ![before](https://github.com/rpmessner/docket/blob/8e014d689c0b3ecf938c95b19ad73f0a4ba5aff9/docket-5h3/running658/built-before.png?raw=true) | ![after](https://github.com/rpmessner/docket/blob/8e014d689c0b3ecf938c95b19ad73f0a4ba5aff9/docket-5h3/running658/built-after.png?raw=true) |
| docket-5h3/running1198 | ![before](https://github.com/rpmessner/docket/blob/8e014d689c0b3ecf938c95b19ad73f0a4ba5aff9/docket-5h3/running1198/built-before.png?raw=true) | ![after](https://github.com/rpmessner/docket/blob/8e014d689c0b3ecf938c95b19ad73f0a4ba5aff9/docket-5h3/running1198/built-after.png?raw=true) |

- A headless window test clicks Approve with the Mac check failing at both widths, and checks that a failed required check removes Approve.
- A test with a stand-in coordinator checks the request to file a ticket is sent once per pull request, head and check, and again when the head changes.
- `scripts/gate.sh` exited 0 at the code of this head (the last commit adds only the briefs, reports and ticket record). The build found no changed pixel in the After pictures after merging pull request 198.

**Not verified:** not tried against a real failing Mac check on GitHub or in your real window. "Asked once" is remembered by the open window, not across a restart, so a restart can ask the coordinator again. The check name must match the job name exactly; if the Mac job is renamed, it blocks again until the setting is updated.

## Merge Danger

**Door:** two-way

**Blast Radius:** medium

Which pull requests can be approved. From here on a real Mac breakage can reach main with only the warning line and the filed ticket as brakes; that is the trade you chose.

🤖 Generated with [Claude Code](https://claude.com/claude-code)
