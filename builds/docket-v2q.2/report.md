## Summary

Captured: 1c1937b2ec5bd116ee19a7dfde5bf93d5a3cb497 6f47700c6501321cafb195ebfbb98fcf2c520cb5

Remote tabs use Local’s selection state machine, pointer handling and copy shortcuts for ticket bodies, notes, documents, list rows, IDs, questions, pull requests and steps. Dragging an ID selects it without opening the row. A click still opens it. Remote prose stays inert rather than resolving links in the local checkout.

Branch `fix/docket-v2q.2-far-select-copy`, clean, not pushed by this build. Implementation `2fcea7c8`, `f21d3244`; conflict resolution `a4cee812`; board_lanes test fix `84efbd5e` (cherry-picked from `ab2f89be`); integration merges `308f6b7e` and `6f47700c`.

## Evidence

- Refreshed `builds/docket-v2q.2/evidence/{before,after,local}.png` under the existing one-change manifest. Please republish all three. The 1198×820 Request::Shot captures use the exact base and tip above. The base used only the capture fixture, with no product changes. Dragging and pressing Ctrl-C left the clipboard unchanged there. At tip, all six far-window tests passed, checking exact clipboard content for both Control and Command keymaps.
- Inspected the captures. The only pixel difference between far before and after is the 206×26 highlight over “Restore the reading position”. Local is byte-identical between base and tip.
- At `6f47700c`, `nice -n 19 env CARGO_BUILD_JOBS=3 RUST_TEST_THREADS=3 scripts/gate.sh` exited 0: 658 window tests passed, 0 failed. Cargo deny OK; lint floor OK (68 entries, 6 crates); text guard OK (1102 tests, 0 expectations); Python 10 and 29 tests OK. `git diff --check` clean. Main checkout `docket check` valid, no errors, two warnings.

## Merge Danger

The earlier conflicts in the window monitor, timer helpers and pull cards are resolved. The exact-base merge was clean. The base now includes the board_lanes fix. No persistence, wire format or public API changes.

## Review notes

- Standards: reused the selection machine and kept pane routing exhaustive. No outstanding findings.
- Spec: all six requested surfaces covered, including dragging without opening a list row. No outstanding findings.
- Risk: remote navigation, timer layout and issue chat controls are preserved. Their tests and Local selection tests passed in the full gate. No outstanding critical or important findings.
- Remaining: owner verification on physical my_mac. Command mapping was tested headlessly, not on macOS. No scratch terminals or live windows started.

## Try it

In the updated native docket window on my_mac, select the desktop tab. Open a ticket, drag across part of its body, press Cmd-C and paste into a text editor. Only the highlighted words should appear. Drag a list ID and copy it without opening the row, then click it normally to open it. Use Ctrl-C on Linux.

No browser preview, unit, owner, URL, database seed, walkthrough or video applies. Regenerate after and Local with `DOCKET_SELECTION_SHOTS=$(mktemp -d) nice -n 19 env CARGO_BUILD_JOBS=3 RUST_TEST_THREADS=3 cargo test -p docket-window --locked input_tests::machines::selection`.
