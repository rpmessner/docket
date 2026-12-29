# Review: docket-jh1 (Send back reaches the right coordinator)

Coordinator t5cg, 2026-12-21. Report: `builds/docket-jh1/report.md`, head `2d16b446a444705bd93de491a7edfe79cd464ac2`.

Accepted, pending a full gate and the owner's answer on the wording.
- **Local checkout:** a verified local checkout wins. A vanished terminal makes Send back re-read the whole roster once, and it never pastes twice.
- **Conflict:** with no local winner and two live remote coordinators for the same pull request, nothing is sent and the card names both. The saved receipt format is unchanged.
- **Tests:** two regression tests failed first, and all 13 send-back tests pass.

The new card line is visible, so the owner was asked to confirm its wording: docket-q-5cea2ac018ce7fc7, with captures at pr-assets 683283ef. The local Send back captures are pixel-identical before and after.

After docket-p9m.19.9 (pull request 506) merges and the wording is answered:
1. Merge main, gate once.
2. Publish, with the conflict captures as the before and after evidence.
