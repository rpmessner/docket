# docket-jh1 build report

Partial: implementation and focused verification are complete. The full gate stopped on the base failure named in the brief. No passing gate receipt exists for `2d16b446a444705bd93de491a7edfe79cd464ac2`.

## What changed

- Send back retries the complete local Herdr roster once if Herdr reports a terminal vanished between listing and lookup. It does not select from a partial roster or retry an attempted paste.
- A verified local checkout wins. If no local checkout wins and two connected machine overviews report live repo coordinators for the exact pull URL, the card names the candidates and no notice goes out. The window does not send to remote candidates. A lone remote candidate remains with its machine's flow.
- The conflict note lives in the window. The saved receipt stays `Local`, so existing readers can read it. The note does not survive a window restart. Approve, its merge guard, and the saved record format are unchanged.

## Evidence

- RED on the brief's base with both regression tests added: `cargo test -p docket-window --locked input_tests::wake::send_back::send_back_` failed twice. The local case recorded `Local` instead of `Sent("River lead")`; the two-machine case lacked `Sent back · coordinator conflict: north/t31, south/t32`. The clean local-precedence control passed without a `watch` entry. The fixture proves that a vanished unrelated terminal is enough to cause the original symptom. It does not establish which Herdr response occurred during the reported incident.
- GREEN on the final source: `nice -n 19 env CARGO_BUILD_JOBS=3 RUST_TEST_THREADS=3 /usr/sbin/mise exec -- cargo test -p docket-window --locked input_tests::wake::send_back` passed all 13 tests. The new tests check the recipient and visible confirmation, the two-machine conflict with no paste, and local precedence. A third overview listing a different pull in the same repo does not contribute to the conflict.
- `input_tests::wake` passed 188 tests before the final lint fixes. Warnings-denied workspace Clippy passed on the final source, and the final gate also passed its format and Clippy steps. `docket check` returned `valid: true` with no errors and unrelated ticket warnings.
- Offscreen input tests drove the actual card. No browser or native preview window was opened. No child agent sessions were launched. Command terminals, all exited: `t69b`, `t69n`, `t69r`, `t69v`, `t6b5`, `t6b6`, `t6bd`, `t6bq`, `t6bw`, `t6c4`, `t6c5`, `t6c6`, `t6c8`.

## Review notes

### Standards

Fixed the gate findings on error erasure, an exhaustive route match, typed fixture data, and function length. Final workspace Clippy passed without lint suppressions. No critical or important findings remain in the diff.

### Spec

The local recipient wins even when both remote overviews list the same pull. With no local winner, the card names the tied candidates. The tests cover both cases through Send back; approval and merge behavior are out of scope for the fix. Remote candidates require an already loaded, connected overview with a healthy pull listing. The window does not guess from checkout or tab names.

### Risk

The key safety check is that ambiguity never causes a paste. The offscreen conflict test checks both the card and an empty recording of Herdr sends, and the local-precedence test checks the guarded send goes to the local terminal. The retry is a roster read before any send, and no serialized variant changed. Live delivery on the owner's machines was not exercised.

## Final gate and remaining work

From the main checkout, the gate invocation was:

```sh
cd ~/dev/utils/docket
timeout 7500 python3 ~/.agents/skills/dispatch/scripts/closeout.py gate docket-jh1 --gate-timeout 7200 --gate 'nice -n 19 env CARGO_BUILD_JOBS=3 RUST_TEST_THREADS=3 scripts/gate.sh'
```

The recorded gate command list had one entry: `nice -n 19 env CARGO_BUILD_JOBS=3 RUST_TEST_THREADS=3 scripts/gate.sh`. It ran from the build worktree on `2d16b446a444705bd93de491a7edfe79cd464ac2`. Output: `check_gate docket-jh1: ok`; format and Clippy passed; `test tests::host_protocol_stays_in_forge ... FAILED`. The failure points to `crates/docket-core/src/slots/reading/collision_model.rs:341`. The gate command exited 101. See `builds/docket-jh1/gate-fail-3.log` in the main checkout. The build does not edit that file or any protected file. Rerun the same gate after the coordinator brings in the base fix.

Commits: `31644d66`, `050869e5`, `2d16b446`. The worktree is clean. Nothing pushed or opened.

## Try it

No preview unit, URL, database, walkthrough, or recording applies to this native window. The focused test command above runs the clickable card in an isolated offscreen window. After the coordinator installs a gated build, use **Send back for a fix** on a blocked pull with a live local coordinator. The card should read `sent to <name>` after delivery.
