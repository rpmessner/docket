# docket-6sw: Carry the pairing ceremony

Passing HEAD: `38654ed2a2456e44b57f5bdee65692cff2e09f35` on `feat/docket-6sw-pairing-exchange`, with integration tip `c22fcdb2ff331906118d90556d1d5f88254671a4` merged. The worktree is clean. The cached integration ref advanced to `1b77418e` during the gate; this report does not claim a test against that newer base.

## What changed

- The owner accepted the operation shapes, recording-side commit decision, protected naming, deletion limits, and scratch verification in `docket-q-15bc8171a5fabe2e`. The operations and state table are in `docs/specs/signed-far-approval.md`.
- The fixed `docket remote pair --json` courier forwards bounded, typed requests to a separate recording-window endpoint. It cannot send window input or grant local consent. Both windows compare the same transcript, including their configured names. The recording window decides after both confirmations and returns an authenticated decision only after its pin is durable. The approving window verifies that decision before pinning. No changes to approval requests, receipt schemas, or merge policy.
- The pairing sheets keep their wording and two-row code layout. Waiting resolves through status if the final reply is lost. Cancel or expiry that wins before the recording decision leaves neither side pinned.
- Unpair disables the epoch and uses the generating provider to delete each key when available. The unavailable production provider no longer reports successful deletion. `docket pull unpair` preserves its existing revocation result and warns on stderr when it cannot verify deletion. Production Rule 1 remains closed.

## Evidence

- `cargo test -p docket-core --lib --locked pull::signed::exchange`: 11 passed. This checks both confirmation orders, the first-click no-pin state, cancel and expiry on either end, matching names and codes, strict parsing, changed store and scope, repeat commit, restart, a lost final reply, and online and offline deletion. Key deletion is verified by failing to sign with the original handle. The first `hello` test failed against the unavailable stub before passing against the recorder.
- `cargo test -p docket-cli --no-default-features --locked --test pairing`: 2 passed. Two scratch instances used the actual CLI courier and Unix socket framing. The enabled scratch case produced matching pins; no listening endpoint produced `unavailable`. Both tests passed again in Bubblewrap with no external network, a cleared environment, read-only test binaries and toolchain, and a bounded scratch filesystem and process limits. This was not a test with two physical machines.
- `cargo test -p docket-cli --no-default-features --locked --test receipt paired_v2_receipt_keeps_exact_six_key_v1_verdict_and_survives_unpair`: passed after the first full gate exposed the CLI exit-status regression. The test now checks that revocation reports success, deletion prints a separate warning, and the historical receipt still gives the same strict verdict.
- The final full gate also ran the window tests, including the fixed two-row fingerprint and route replacement checks. `docket check` in the main checkout returned `valid: true`, with no errors. `git diff --check c22fcdb2...HEAD` passed.

## Review findings

### Standards

Reviewed against the brief base `9d4c274f6ca2c06c0f2a86c626ce7ad56c5a7cfc`, with the ticket delta isolated against `c22fcdb2`. The recording ceremony uses one exhaustive `docket-fsm` table. I/O stays outside `step`. The 80 state/event pairs are exercised and only the second-consent edges may pin. Fixed a request decoder that accepted unknown outer fields and replaced it with a strict envelope. No lint exceptions. The original-base diff includes trailing spaces in two incoming integration reports; the ticket delta does not.

### Spec

Fixed two issues in review: the live fingerprint now uses the sheet's approved two rows, and both sheets receive peer-consent feedback. Old or disabled peers cannot start an exchange. The CLI revocation compatibility finding above is fixed and retested. No open Critical or Important findings within the agreed scope.

### Risk

The safety check at the write boundary is the recording decision: one verified consent writes no pin, while a second valid consent before the deadline can publish once. The scratch tests exercise that boundary through production exchange code. The CLI relay has no key provider or local-consent operation. The approval receipt and merge-verdict behaviour retain their previous contract. A partition or crash after recording publication can still leave only the recording pin. The approving window tries status rather than replaying consent. If it cannot recover the decision, recording-side revocation is required before re-pairing. Hardware key deletion and the live protected deployment on both platforms remain unverified and are outside this build's production gate.

## Commits and final gate

Ticket commits: `7599377a`, `8720ebdf`, `a0db69d5`, `cbc92c4b`, `576a392b`. Final integration merge: `38654ed2`.

Run from `~/dev/utils/docket`:

```sh
timeout 6000 python3 ~/.agents/skills/dispatch/scripts/closeout.py gate docket-6sw \
  --gate-timeout 5400 \
  --gate 'nice -n 19 env CARGO_BUILD_JOBS=3 RUST_TEST_THREADS=3 scripts/gate.sh' \
  --gate 'python3 -B -m unittest discover -s .agents/skills/verify-merge'
```

Both commands returned 0 at `38654ed2`. `gates.json` records the exact head, base, and order. The terminal printed:

```text
check_gate docket-6sw: ok
gates feat/docket-6sw-pairing-exchange: ok
```

An earlier run stopped at the shared-slot timeout and another ended during reboot. The final run used the coordinator's longer timeout and the same shared slot policy.

No preview, browser, real pairing test, or scratch desktop window. No child agents. Command terminals are finished: `t48b`, `t48d`, `t48g`, `t48h`, `t48j`, `t48n`, `t48p`, `t48q`, `t48t`, `t48w`, `t490`, `t492`, `t494`, `t496`, `t49d`, `t49j`, `t4bf`, `t4bt`, `t4bx`, `t4c0`, `t4cr`, `t4cx`, `t4cz`, `t4dh`, `t4h3`, `t4hy`, `t4jt`. Nothing pushed or published.
