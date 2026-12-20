## Summary

Tickets: docket-6sw
Design: None: nothing a user sees changes.

Pairing for signed far approvals now runs as a real two-window ceremony. The fixed `docket remote pair --json` courier carries typed requests between the windows. The recording window decides only after both owners confirm, and answers only once its pin is durable. The approving window checks that decision before pinning.

```text
pairing (one docket-fsm table, I/O outside step; 80 state/event pairs exercised)
  hello → both sheets show the same transcript (names + two-row code)
  first confirm        → no pin anywhere
  second confirm, in time → recording window pins, returns signed decision
                          → approving window verifies, then pins
  cancel / expiry before the decision → neither side pinned
  lost final reply     → approving window asks status; never replays consent
unpair
  disable the epoch; delete each key through its provider when available
  provider unavailable → revocation still succeeds; stderr warns deletion is unverified
```

The courier has no key provider and can't send window input or grant local consent. Approval requests, receipt schemas, merge policy and the pairing sheets' wording and layout are unchanged. Production Rule 1 stays closed. Decisions are in docket-q-15bc8171a5fabe2e and `docs/specs/signed-far-approval.md`.

## Evidence

- **Before:** the first `hello` test failed against the unavailable stub. The first full gate caught a CLI regression: `docket pull unpair` stopped reporting success when key deletion couldn't be verified.
- **After:** 11 exchange tests pass: both confirmation orders, first-click no pin, cancel and expiry on either end, strict parsing, changed store or scope, repeat commit, restart, lost final reply, and deletion online and offline (checked by failing to sign with the old handle). Two CLI tests run two scratch instances through the real courier and socket framing, and pass again sandboxed with no network. The paired-receipt test now checks that revocation succeeds, the warning prints separately, and the old receipt keeps its strict verdict.
- Gates `nice -n 19 env CARGO_BUILD_JOBS=3 RUST_TEST_THREADS=3 scripts/gate.sh` and `python3 -B -m unittest discover -s .agents/skills/verify-merge` exit 0 at 38654ed2 on base c22fcdb2.
- **Not verified:** two physical machines, hardware key deletion, and the live protected setup on Linux and macOS. A crash right after the recording window publishes can leave only its pin; recovery is revoking there before re-pairing.

## Merge Danger

**Door:** two-way

**Blast Radius:** pairing

Pairing only runs when both owners confirm on both windows; production signed approval stays closed, so nothing merges differently after this lands.

🤖 Generated with [Claude Code](https://claude.com/claude-code)
