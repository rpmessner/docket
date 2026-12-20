# docket-xg4.36 design report

Recommend **Ticket ID font**. Outside-epic IDs match epic IDs at 12 px monospace using `Theme::ticket_id_cached`. They keep their accent color and 14 px line height. At 658 and 1198 px the pictured IDs fit without changing the rows. No second option is needed.

The throwaway commit `7f9a6044ac3e6e982f37770ad58b31b47549bc98` contains the toggle in `crates/docket-window/src/board/standalone.rs` and the capture script `scripts/outside-ids-prototype.py`. No product change was published or merged. The working tree is clean.

## Evidence

The design pack is `builds/docket-xg4.36/evidence/design-pack.md`. Local captures are under `.pi/design/docket-xg4.36/`. In order: today's Board at 658 dark, then Ticket ID font at 658 dark, 658 light, 1198 dark and 1198 light.

Image: https://github.com/rpmessner/docket/blob/fbbb7865cbc707b46663072922066356b40ed7ff/docket-xg4.36/board-658-dark/before.png?raw=true
Image: https://github.com/rpmessner/docket/blob/fbbb7865cbc707b46663072922066356b40ed7ff/docket-xg4.36/board-658-dark/ticket-id-font.png?raw=true
Image: https://github.com/rpmessner/docket/blob/fbbb7865cbc707b46663072922066356b40ed7ff/docket-xg4.36/board-658-light/ticket-id-font.png?raw=true
Image: https://github.com/rpmessner/docket/blob/fbbb7865cbc707b46663072922066356b40ed7ff/docket-xg4.36/board-1198-dark/ticket-id-font.png?raw=true
Image: https://github.com/rpmessner/docket/blob/fbbb7865cbc707b46663072922066356b40ed7ff/docket-xg4.36/board-1198-light/ticket-id-font.png?raw=true

The title still leads each row. The IDs now look like the same kind of metadata in both sections. Accent contrast on the standalone row measures 6.98:1 in dark and 6.73:1 in light. No new click target, copy, or layout change. The narrow before/after pixel comparison located the text differences on the two ID lines; the two existing Building spinners also changed frames between shots.

## Review notes

- Standards: Ready for design review. The proposal reuses the existing helper. The capture script runs a separate headless Sway on synthetic tickets and stops the processes it starts. No Critical or Important findings.
- Spec: Ready for design review. Each proposal shot shows an epic ID and both standalone IDs in the same window. No Critical or Important findings.
- Risk: Not applicable. No persistence, public API, wire format, shared config, or concurrency changes. Input and screen-reader behavior were not tested; the mockup does not change handlers.

## Verification

- `nice -n 19 env CARGO_BUILD_JOBS=4 /usr/sbin/mise exec -- cargo build --locked -p docket-cli --bin docket` exited 0. Build terminal: `t387`, exited.
- `python3 scripts/outside-ids-prototype.py target/debug/docket` exited 0. Inspected all five headless Sway captures and confirmed the 658 × 618 and 1198 × 618 dimensions. No scratch window remains.
- On `7f9a6044ac3e6e982f37770ad58b31b47549bc98`, `git diff --check 793ad20291e89ba9098e58b966c2a83f140f1ef5...HEAD` and `/usr/sbin/mise exec -- cargo fmt --all --check` passed. `docket check` in the main checkout reported `valid: true`, no errors and existing ticket warnings.
- The brief lists no close-out gate commands for this mockup round. No browser or preview check applies.

Remaining: owner design pick, then a separate product build if approved. Keep the prototype off the integration branch.

## Product comparison

Captured: 9d4c274f6ca2c06c0f2a86c626ce7ad56c5a7cfc d1126b12d0b1525c381b09076849eaeea8ad9db9

The four before/after pairs are listed in `evidence/manifest.json`. See `report-r2.md` for the product build.
