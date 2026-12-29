## Summary

Tickets: docket-xg4.43
Design: docket-xg4.43 docket-q-13770cf7b77d439d 09e93f273c968fa7f5bfbd1a276e37ad645b359807291ba1eff480d7c393ed5e Beside marks
Visual change: docket-xg4.43/board-658-light: Copy is hidden at rest, and the title sits directly below the ID. The ID on atlas-1.8 stays about 13 px lower than its neighbors, as pictured in Beside marks.
Visual change: docket-xg4.43/copy-revealed-658-light: Hover reveals Copy in the top row beside the Ready and approval marks.
Visual change: docket-xg4.43/board-1198-dark: The wide layout is unchanged. Only the animated Building ring differs between captures.

Board cards no longer leave an empty line between the ticket ID and the title. The cause: `Theme::card_number` added the Copy button as a separate child, which wrapped to its own row on narrow cards, even while hidden. On compact cards, Copy now sits in the top row beside the status marks. It still appears on hover, and clicking it copies the ID without opening the card. The wide layout is unchanged.

## Try it

Open the Board in a narrow window (about 658 px) and find a card whose title wraps. The title sits directly under the ID. Hover the card: Copy appears in the top row beside the marks, and clicking it copies the ID without opening the card.

## Evidence

Captured: 679b574191c8939b34a607dca786712578865c73 2a52b5a03fed36b93ebfe6a94d662431201bf726

[Manifest](evidence/manifest.json): three pairs of native crops from private headless Sway. The base and final binaries rendered the same fictional Atlas repo. The capture script verified each window's PID, source SHA, focused Board, and dimensions. All capture processes exited. The only Docket window on Hyprland belonged to the normal session.

The rendered test `cargo test --locked -p docket-window input_tests::wake::pickup_rows -- --exact` failed on the base. At 658 px the title began at y=312.5 and the ID at y=272.5, exceeding the test's 22 px limit. The same test passes with the fix at 658 and 1198 px. It also checks placement and verifies that Copy writes the ID to the clipboard without changing the selection. The Board-focused suite (`cargo test --locked -p docket-window -- input_tests::wake::pickup_rows input_tests::board_lanes`) passed 29 tests. `docket check --json` in the main checkout returned `valid: true` and no errors, with existing tracker warnings.

### Pixel differences from the pick

`magick compare -metric AE` compared each final After with its pinned `beside-marks.png` at `4f0490e40bc136239d77acdd4c701e406576f537`. The RGB differencing bounds fall entirely within the animated Building ring on atlas-1.3. The card body, text, marks on the other cards, and Copy button match the pick. The wide Before and After also differ only within that ring.

| Change | AE output | Differing RGB pixels | Bounds in crop |
| --- | --- | ---: | --- |
| `board-658-light` | `8.47712 (0.000160479)` | 60 | x=139 to 150, y=9 to 20 |
| `copy-revealed-658-light` | `4.7451 (8.98284e-05)` | 60 | x=140 to 150, y=9 to 20 |
| `board-1198-dark` | `4.11373 (8.44361e-05)` | 57 | x=247 to 257, y=11 to 22 |

The gate (`scripts/gate.sh`) passes at be03a105.

## Merge Danger

**Door:** two-way

**Blast Radius:** board-cards

Card text, marks and lanes are unchanged. No keyboard-focus or forced-colours check was run; the hover, focus and clipboard code is unchanged.

🤖 Generated with [Claude Code](https://claude.com/claude-code)
