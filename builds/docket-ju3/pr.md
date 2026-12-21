## Summary

Tickets: docket-ju3

Design: docket-ju3 docket-q-ba9addb2433e594c 01ffc4f6980f8bf1125e488dcc29eab0e7981a38209a1da594ca45242e6cd08a Notice

Visual change: docket-ju3/before-658: narrow, a parked ticket whose proposal is incomplete: a notice above its buttons says it cannot be approved yet and why, and Use epic approval and Approve show a lock. The old one-line "Missing: ## For you" message with Dismiss is gone.

Visual change: docket-ju3/before-1198: the same, wide.

Visual change: docket-ju3/refused-658: narrow, after clicking a locked button: the notice reads "Not approved · Proposal incomplete" and says whether the coordinator was told. A successful approval shows an Approved badge, the ticket title and Undo.

Visual change: docket-ju3/refused-1198: the same, wide.

Backlog now tells you why a parked ticket cannot be approved, and does something about it. This builds your pick, "Notice". It fixes what you reported: clicking Use epic approval or Approve appeared to do nothing, with only a line of raw heading names to explain it.

```diff
 Backlog row, proposal incomplete
-  Use epic approval | Approve | Close as stale        click: a "Missing: ## For you, ..." line appears at the top
+  notice above the buttons: written before proposals were required; its coordinator must complete it
+  Use epic approval and Approve show a lock            click: asks that project's coordinator to complete the proposal
+  the notice then says: Coordinator notified / not reachable / could not confirm
 Backlog row, any ticket
-  Use epic approval on every row
+  Use epic approval only where an approved epic covers the ticket (never on an epic itself)
 after a successful approval
-  "ID · Approved" and Undo
+  Approved badge, the ticket title, Undo at the right
 automatic parking
+  an epic with open or in-progress children is no longer parked (this is why a finished-looking epic showed up in Backlog)
```

For agents: `docket show ID --json` gains `proposal_complete`.

## Try it

After this is installed: Tickets, Backlog. A ticket written before proposals were required shows the notice and locked buttons; click Approve on it and the notice says whether its coordinator was told.

## Evidence

Captured: 86b7fa1461e1aaced386c443807f9809827cf7df fa9ce756bf5aa9f2dd766225aae22805ea2e799f

Offscreen renders of the built Backlog list with made-up data (eight parked tickets in two projects). "Before" is the same data and clicks on the code before this change.

| Change | Before | After |
| --- | --- | --- |
| docket-ju3/before-658 | ![before](https://github.com/rpmessner/docket/blob/e07f55a9ed8faa0e41658b330aa0ccf6ead9991a/docket-ju3/before-658/built-before.png?raw=true) | ![after](https://github.com/rpmessner/docket/blob/e07f55a9ed8faa0e41658b330aa0ccf6ead9991a/docket-ju3/before-658/built-after.png?raw=true) |
| docket-ju3/before-1198 | ![before](https://github.com/rpmessner/docket/blob/e07f55a9ed8faa0e41658b330aa0ccf6ead9991a/docket-ju3/before-1198/built-before.png?raw=true) | ![after](https://github.com/rpmessner/docket/blob/e07f55a9ed8faa0e41658b330aa0ccf6ead9991a/docket-ju3/before-1198/built-after.png?raw=true) |
| docket-ju3/refused-658 | ![before](https://github.com/rpmessner/docket/blob/e07f55a9ed8faa0e41658b330aa0ccf6ead9991a/docket-ju3/refused-658/built-before.png?raw=true) | ![after](https://github.com/rpmessner/docket/blob/e07f55a9ed8faa0e41658b330aa0ccf6ead9991a/docket-ju3/refused-658/built-after.png?raw=true) |
| docket-ju3/refused-1198 | ![before](https://github.com/rpmessner/docket/blob/e07f55a9ed8faa0e41658b330aa0ccf6ead9991a/docket-ju3/refused-1198/built-before.png?raw=true) | ![after](https://github.com/rpmessner/docket/blob/e07f55a9ed8faa0e41658b330aa0ccf6ead9991a/docket-ju3/refused-1198/built-after.png?raw=true) |

- Tests cover both locked buttons by mouse and by keyboard, one request per ticket however often you click, an unreachable coordinator, two projects, approval and Undo, and the parking sweep with open, in-progress, parked and closed children.
- A locked click can no longer reach the code that writes an approval.
- `scripts/gate.sh` exited 0 at the code of this head (the last commit adds only the briefs, reports and ticket record). The build found no changed pixel in the After pictures across its two merges of the integration branch.

**Not verified:** not tried in your real window or with a real coordinator receiving the request. "Asked once" is remembered by the open window, not across a restart. The sizes differ slightly from the mockup you picked (the real list is about 2 percent taller).

## Merge Danger

**Door:** two-way

**Blast Radius:** small

Backlog rows and the automatic parking sweep. The sweep change means fewer tickets are parked than before, never more.

🤖 Generated with [Claude Code](https://claude.com/claude-code)
