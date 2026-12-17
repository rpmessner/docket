## Summary

Remote tabs now use Local’s selection state machine, pointer handling and copy shortcuts. This covers ticket bodies, notes, document text, list rows and IDs, question cards, pull requests and steps. Dragging an ID selects it without opening the row; clicking still opens it. Remote prose stays inert rather than resolving links against the local checkout.

Branch `fix/docket-v2q.2-far-select-copy`, clean, no push. Commits `2fcea7c83d26f7a866748c676a0c32173a9ba485` and `f21d3244ae482c1dd64d7801c25f34d270bdca74`.

## Evidence

- All six new window tests failed before wiring selection. At HEAD all six passed, each checking exact clipboard text with both Control and Command mappings. The focused machine and selection run passed 36/36.
- `builds/docket-v2q.2/evidence/manifest.json` lists one change. The 1198×820 Request::Shot images show the far reader before and after dragging, with Local as extra. Inspected all three; the after and Local captures reproduced byte-for-byte at HEAD.
- `nice -n 19 env CARGO_BUILD_JOBS=3 RUST_TEST_THREADS=3 scripts/gate.sh` exited 0. Window: 637 passed, 0 failed. Cargo deny: advisories, bans, licenses, sources OK. Lint floor OK (68 entries, 6 crates). Text guard OK (1071 tests, 0 expectations). Python: 10 and 23 tests OK. Main checkout `docket check`: valid, no errors, seven existing warnings.

## Merge Danger

Other far-view builds may overlap in `machines/view.rs` and `machines/view/tickets.rs`. Preserve selection handlers and row click checks when integrating. No persistence, wire format, public API, shared configuration or concurrency changes.

## Review notes

Compared with `8231333585d7a0eda8b82ee639f8e8f96e7611d2` in this session.

- Standards: fixed the initial Clippy findings with exhaustive pane matching, atomic fixture replacement and a semicolon. No outstanding findings.
- Spec: included decision feedback and read-only IDs in the selectable text. All six requested surfaces covered. No outstanding findings.
- Risk: Local-only menu, navigation and scroll handlers stay local. Machine and page changes clear selection; drag scrolling uses the active machine’s handles. Local selection and machine navigation tests passed. No outstanding critical or important findings.
- Remaining: owner check on physical my_mac against the desktop. Command mapping was tested headlessly, not on macOS. No scratch terminals or live windows started.

## Try it

In the updated native docket window on my_mac, select the desktop tab, open a ticket, drag across part of its body, press Cmd-C and paste into a text editor. Only the highlighted words should appear. Drag a list ID: it should copy without opening the row. Click it normally to open it. Use Ctrl-C on Linux.

No browser preview, unit, owner, URL, database seed, walkthrough JSON, recording or video applies. To regenerate the after and Local captures from this worktree: `DOCKET_SELECTION_SHOTS=$(mktemp -d) nice -n 19 env CARGO_BUILD_JOBS=3 RUST_TEST_THREADS=3 cargo test -p docket-window --locked input_tests::machines::selection`.
