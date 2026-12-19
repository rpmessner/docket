# docket-nwi.13 — round 2, PR #415

Merged the integration branch through #421 (`58c4e1e1`). New head: `39d8384bf173e71180944d6b278051fa926d21bf`. No push.

## Conflict resolution

- `crates/docket-cli/src/slots.rs`: kept the finishing/self/release actions and standings alongside #414's grant notices. Both plain reads and action reads use the same path: commit the new history lines, release the machine lock, then send notices for the grant lines from that append. Re-reading a grant does not send another notice.
- `crates/docket-core/tests/slot_history.rs`: kept both sets of imports and tests, including #414's one-notice-per-grant and regrant coverage.
- #418 merged without conflict: plain reads and `act_on` share the grant writer, which sets the optional `total` on every newly granted line. Extended the CLI resume test to check the total in both grant lines and verify that the action's resume grant sends one notice, with none added by the following capacity read.
- #420's receipt store and pull-show code match integration. #421 merged without conflicts. The skills companion sk-vk9 is already merged, per the coordinator.

## Verification

- Formatting check and focused core slot suites (`slot_history`, `slot_lifecycle`, `slot_pause`, `slots`, `slots_replay`): 45 tests passed. CLI `slots`: 26 passed, including the notice and `total` checks.
- Full gate from `~/dev/utils/docket`, after merging #421:
  `timeout 3600 python3 ~/.agents/skills/dispatch/scripts/closeout.py gate docket-nwi.13 --gate 'nice -n 19 env CARGO_BUILD_JOBS=3 RUST_TEST_THREADS=3 scripts/gate.sh'`
  Output: `check_gate docket-nwi.13: ok`; `gates feat/docket-nwi.13-count-everything: ok`. `gates.json` records base `58c4e1e1`, head `39d8384b`, exit 0.
- Notice delivery was tested with fake Herdr; no live notices, test terminals, or windows were started.
