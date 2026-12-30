# docket-uba.3 — saved board moves

Commit `8e822989` on `feat/docket-uba.3-board-moves`, based on `793404a4` (#694). Nothing pushed.

- Foreman moves the card on first accepted progress; the coordinator route moves it on a journaled terminal start or self-redeem. Grants and bare redeems leave it Ready. A launch failure with a reason blocks the card and shows that public reason; a failure without one leaves it Ready for retry.
- A Foreman question blocks until the answer is acknowledged. The coordinator reports waits and clears them with `hold` and `release`; `release` can also clear an ended Foreman failure, not a live Foreman ask. A queued fix returns to Ready. Replayed frames and slot actions do not repeat the move or launch a second run.
- A validated Foreman merge ask for the current open pull head, or the coordinator's pull hold, moves the card to Review. Approval waits and close-out stay in docket-uba.4. Board enablement, Home/Triage/Backlog, slot accounting and collision admission are unchanged.

**Try it:** In this worktree, run `cargo +1.101.0 test -p docket-cli --no-default-features --locked --test connect`. The reconnect test checks Ready → In progress → Blocked → In progress; the pull tests check Review and the coordinator fix retry. No live board or window is needed.

**Verified:** Foreman and coordinator pickup tests failed on Ready before implementation; Foreman failure clearance failed on Blocked before its fix. The merged checkout passed all 26 connection tests, 128 slot tests, four slot-lock tests, the exhaustive capacity check, no-desktop build, formatting, repository check, and lint/text/Python/mac checks. Rust 1.101.0 Clippy reported the same eight diagnostic sites as main `793404a4` (docket-cc1). The subsequent full workspace run failed only at main's known `owner_unfixable_picture_offers_send_back`. `cargo deny` matched main's RUSTSEC-2026-0740/-0741 failures (docket-pec); no lockfile change. Logs: `/var/tmp/docket-uba3.UALCSS/`.
