# Ticket-page Approve button

Captured: 461a96e40432d4f7cdd5ff3826fde0d6f8152b8a 821f9f739636b299907c1df36cb720db0c722000

Approve now sits beside ⋯ in the ticket footer. Backlog tickets show Approve without an empty menu. If approval is blocked, the reason sits under the status. On approved tickets, Do first stays beside ⋯; Pause and the other ticket actions are in the menu. Chat, approval records and the ticket header are unchanged.

**Try it:** Open an undecided ticket you intend to approve. Click **Approve** once. Reopen it and check that ⋯ offers **Remove approval**. On a ticket approved through its epic, look for **Approve separately** instead. Tab reaches Approve and then ⋯; Down opens ⋯ and Escape closes it without closing the reader.

**Pictures:** [Direct approval before](evidence/undecided-before.png) / [after](evidence/undecided-after.png), [ticket actions before](evidence/approved-menu-before.png) / [after](evidence/approved-menu-after.png), [refusal before](evidence/refusal-before.png) / [after](evidence/refusal-after.png). [More states](evidence/extra/) include Backlog, inherited approval and closed tickets. Both sides are normal dev builds at 1600 × 1000 in private Sway, with the same made-up Harbour tickets and isolated Herdr and forge stubs. The private session is closed.

**Verified:** The one-click test failed on the old footer and passed on the new one. In private Sway, clicking Approve saved undecided and Backlog approvals; keyboard Remove approval cleared an own mark, and Approve separately saved an own mark. Do first saved its entry, and Pause and Move to Backlog opened their existing forms. The missing-answer button did not write. The paired-machine input test checked the remote `mark_go` request; no live paired machine or Chat launch was used in the capture. `docket check` passed with existing ticket warnings. `nice -n 19 env CARGO_BUILD_JOBS=3 RUST_TEST_THREADS=3 scripts/gate.sh` passed (one macOS test skipped).
