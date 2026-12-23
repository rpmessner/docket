# docket-w5n: Mac List row menu

The popup ignores outside scroll for dismissal when the event is precise and both axes move less than one logical pixel. A one-pixel-or-larger delta on either axis or a line-based wheel event still dismisses the menu immediately. A delta threshold, unlike a grace period, does not block a deliberate scroll just after opening. Menu placement, appearance, and click handling are unchanged.

Fix: `a0fce3da1a56b19a5f5ebd171f9bc217829ef3c3`. Merged cached `origin/main` at `f8e364126ac4675e58befc9342632ba623d49a88` (#506) without conflicts. Tested HEAD: `a88634b741dfca14bad0c4f24f7d329915079d69`. The diff against `origin/main` contains only `crates/docket-window/src/menu/popup.rs` and `crates/docket-window/src/input_tests/menu.rs`.

## Evidence

- Before the fix, the window input test opened the List row menu near the right edge and failed after a precise `(0.25, -0.5)` pixel scroll at the click position: `subpixel scroll dismissed the List row menu`. The identical test passed after the fix.
- After merging #506, `nice -n 19 env CARGO_BUILD_JOBS=3 RUST_TEST_THREADS=3 cargo test -p docket-window menu` passed all 49 tests. The new dismissal test covers an immediate outside scroll, the signed one-pixel boundary, and a line-based wheel event.
- Recorded gate command list: `nice -n 19 env CARGO_BUILD_JOBS=3 RUST_TEST_THREADS=3 scripts/gate.sh`.
- From `~/dev/utils/docket`, ran `timeout 7500 python3 ~/.agents/skills/dispatch/scripts/closeout.py gate docket-w5n --gate-timeout 7200 --gate 'nice -n 19 env CARGO_BUILD_JOBS=3 RUST_TEST_THREADS=3 scripts/gate.sh'`. Terminal `t6v5` exited 0. Output: `check_gate docket-w5n: ok` and `gates fix/docket-w5n-mac-menu: ok`. The adjacent `gates.json` pins the exit-0 receipt to the tested HEAD above. The earlier `host_protocol_stays_in_forge` failure did not recur.

## Review notes

- **Standards:** Ready. No findings. The input guard uses GPUI pixel types and the existing dismissal path; it adds no menu state, timing dependency, or lint exception.
- **Spec:** Ready at the window-event seam. No findings. Both new tests pass; existing menu tests cover opening, click-away, and action selection. Not verified: native Mac trackpad input. Neither build session had a trackpad for that check.
- **Risk:** Not applicable. No persistence, wire format, public API, shared configuration, or concurrency changes.
- No scratch sessions or preview windows were opened. Remaining verification is the owner's live Mac check after install.

## Try it

After install on `work_mac`, open List. Two-finger click at 20 spots across several ticket rows, including near the Age and Changed columns and on the bottom rows. Each menu should stay open until you choose an item or click away. Then reopen a row menu and deliberately two-finger scroll outside it. It should close immediately. Please report if a click still closes the menu by itself, and where on the row you clicked.
