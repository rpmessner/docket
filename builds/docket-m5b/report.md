# Foreman notice routing

Commit `ce553a66`, based on `0a6194a4`. Nothing pushed.

The duplicate slot notice came from a race between readers. The slot reader suppressed only grants it offered to Foreman in the same read. A window or `docket capacity` read could grant and notify first, then Foreman would offer the same grant. The approval sender had a separate problem: it pasted to the coordinator without checking the run ledger.

Connected Foreman now ranks and offers eligible new grants together. Approve still saves the exact-head receipt, but only the Foreman run gets the pinned merge answer. Other tickets keep their coordinator notices. Disconnect before the first progress warns the coordinator without releasing the offer. Decline warns after releasing the slot. The spec records both rules.

On Rust 1.101.0, `scripts/gate.sh` stopped at existing Clippy findings. A separate-target comparison against main found no new diagnostics. The later gate steps passed, including the no-desktop build, 2,809 workspace tests, cargo-deny, the lint and text guards, and both Python suites. After fast-forwarding, 54 approval tests and the new epic confirmation test passed. `docket check` reported no errors. Build scratch directories were removed.

To try it in the second trial, run `docket capacity` after Go and watch for the offer. The coordinator should receive neither `Slot granted` for that ticket nor `[docket pull] Approved` after Approve. Foreman should get the offer and pinned answer. Without Foreman, expect both coordinator notices. An unclaimed disconnect should warn but keep the offer open; a refusal should warn and release the slot. Tested with scratch repos and a recording Herdr stand-in, not with the live Foreman service.
