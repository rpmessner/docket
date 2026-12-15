# docket-b08 round 2 — split desk merge

`c3c9001` on `150300c`, clean branch `feat/docket-b08-go-pickup-state`. No push or PR.

Extracted `Shell::scroll_state()` from `state()` in `crates/docket-window/src/control.rs`. It collects the eight wire scroll offsets, including the uniform list's own handle. No field, lint, or configuration changes. Reviewed the pickup diff for tab and place lists: none of its own. Pickup titles already use the shared decision transition, which records visits.

Extended `input_tests::wake::pickup_rows` to select Backlog before Go at both widths. At 1198, Back from a held ticket restores Backlog and Go, Forward reopens the ticket, and neither sends another wake. Inspected both GPUI headless captures: `/tmp/b08r2/pk-1198.png` has Backlog beside all four pickup states; `/tmp/b08r2/pk-658.png` shows all four in Decisions with Backlog retained in Tickets. No desktop window launched; only existing PID 415496 with normal runtime remained, untouched.

Try `cargo test -p docket-window --locked pickup_rows`. To regenerate both captures, set `DOCKET_PICKUP_SHOTS` to an empty directory for that test.

`scripts/gate.sh` exited 0 (`/tmp/b08r2/gate.log`), including 184 window tests. `cargo build -p docket-cli --locked`, `target/debug/docket check` and `git diff --check 150300c...HEAD` passed. Existing stale mark warning for closed docket-b1n remains.

```text
text guard ok (316 tests, 0 expectations)
..........
----------------------------------------------------------------------
Ran 10 tests in 0.275s

OK
```
