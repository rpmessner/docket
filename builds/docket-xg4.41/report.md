# docket-xg4.41: Already fixed on main

The Board and List both show the claimed ticket `atlas-1` (Print the trail map) as **Blocked** and say **Hold unreadable**. This holds at 1198 dark and 658 light on `29730edbf4c0191cd17c404208c147a63857b16d`. The readable control ticket, `atlas-2`, is Stalled in both views. The footer reads **1 stalled** in both views and sizes, excluding `atlas-1`.

`0dba43e465c07d49bb6854c12534d07f58c0b47f` (Unify the window Stalled rule and separate coordinator handoffs), merged in #502 at `29ce9868`, introduced `Shell::ticket_display`. The Board and List now use its Blocked projection for unreadable records. The List renders the record-specific reason, and the footer counts only `Display::Stalled`. The same commit added `unreadable_hold_and_question_are_blocked_on_board_and_list`.

## Evidence

| Window | Board lane | List row |
| --- | --- | --- |
| 1198 dark | [Board](evidence/verified/board-1198-dark.png) | [List](evidence/verified/list-1198-dark.png) |
| 658 light | [Board](evidence/verified/board-658-light.png) | [List](evidence/verified/list-658-light.png) |

Built the unchanged base with `nice -n 19 env CARGO_BUILD_JOBS=3 cargo build -p docket-cli --locked --offline` (exit 0, Herdr `t69q`). Captured and inspected native screenshots with `python3 -u .pi/capture-xg4.41.py` (exit 0, Herdr `t6b3`). The script uses a private headless Sway instance, synthetic tickets, an invalid hold record, and a fake Herdr reading with no builds running. The first capture run (`t69x`) ran with Herdr offline; the final images use the readable Stalled control to show what the footer counts. All scratch windows and compositors exited. The owner's window was not used.

The Blocked label and warning are visible without relying on color. Neither is clipped at 658. The Board gives a little more context with “Held · state unknown”; the List's inline reason stays on the same row. No design choice remains.

## Review notes

- **Standards:** No tracked diff from the pinned base; no product or prototype commit.
- **Spec:** Confirmed Board, List, and footer behavior with a claimed ticket and unreadable hold. The earlier mockups on `40833877` are historical, not current evidence.
- **Risk:** No changes to review. The unreadable-question case exists in the checked-in regression but was not replayed here. No test suite or closeout gate ran for this verification-only round. `docket check` returned valid with no errors and existing repo warnings.

No options were created or published. Recommend closing the ticket as already fixed by #502.

## Pictures

Published by the coordinator to pr-assets.

Image: https://github.com/rpmessner/docket/blob/198f1c90e20d42bb83a0b17e8134685f351dac7b/docket-xg4.41/verified/board-1198-dark.png?raw=true
Image: https://github.com/rpmessner/docket/blob/198f1c90e20d42bb83a0b17e8134685f351dac7b/docket-xg4.41/verified/list-1198-dark.png?raw=true
Image: https://github.com/rpmessner/docket/blob/198f1c90e20d42bb83a0b17e8134685f351dac7b/docket-xg4.41/verified/board-658-light.png?raw=true
Image: https://github.com/rpmessner/docket/blob/198f1c90e20d42bb83a0b17e8134685f351dac7b/docket-xg4.41/verified/list-658-light.png?raw=true
