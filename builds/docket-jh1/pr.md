## Summary

Tickets: docket-jh1
Design: None: the one new line was confirmed by the owner in docket-q-5cea2ac018ce7fc7 (accepted).

**Send back** reaches the right coordinator. A checkout on this machine wins. When none owns the pull request and two other machines each report a live coordinator for it, docket sends nothing and names both on the card, instead of "no coordinator to tell".

```diff
 Send back for a fix
   resolve the contact
+    a verified local checkout's coordinator wins
+    a vanished terminal: re-read the whole roster once (never paste twice)
+    no local winner and two live remote coordinators for the same pull request
+      -> send nothing; card: "Sent back · coordinator conflict: north/t31, south/t32"
   saved receipt format: unchanged
```

## Evidence

Captured: 29730edbf4c0191cd17c404208c147a63857b16d 2d16b446a444705bd93de491a7edfe79cd464ac2

| Change | Before | After |
| --- | --- | --- |
| docket-jh1/conflict-1198-dark | ![before](https://github.com/rpmessner/docket/blob/683283ef86301db95509b9c6a657ec04611ea2cb/docket-jh1/conflict-1198-dark/before.png?raw=true) | ![after](https://github.com/rpmessner/docket/blob/683283ef86301db95509b9c6a657ec04611ea2cb/docket-jh1/conflict-1198-dark/after.png?raw=true) |
| docket-jh1/conflict-658-light | ![before](https://github.com/rpmessner/docket/blob/683283ef86301db95509b9c6a657ec04611ea2cb/docket-jh1/conflict-658-light/before.png?raw=true) | ![after](https://github.com/rpmessner/docket/blob/683283ef86301db95509b9c6a657ec04611ea2cb/docket-jh1/conflict-658-light/after.png?raw=true) |

Made-up data, in a private offscreen window. The ordinary local Send back ("sent to Atlas coordinator") is pixel-identical before and after.

- **Before:** two regression tests failed. With a vanished local terminal there was no roster re-read. With two remote coordinators, the old line was shown and a send was attempted.
- **After:** all 13 send-back tests pass. The offscreen conflict test checks the card and an empty record of Herdr sends; the local-precedence test checks the guarded send goes to the local terminal.
- **Not verified:** a live two-machine conflict.

## Merge Danger

**Door:** two-way

**Blast Radius:** send-back

A wrong contact choice sends nothing rather than pasting to the wrong session.

🤖 Generated with [Claude Code](https://claude.com/claude-code)
