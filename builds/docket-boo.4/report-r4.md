# docket-boo.4: PR #664 recapture after #662

Captured: 22a8f94699955e7e2b6e656d145fe9932444d2e9 876a04754d89e194c628a30dd5eb20fea3b5381e

Merged `origin/main` without conflicts. The shared-control check passed without changes. The branch is clean and was not pushed. A fresh fetch confirmed the captured base was still the tip of `origin/main`.

Recaptured all five [manifest pairs](evidence/manifest.json) and the supplemental light and dark views. Both sides used normal dev-profile binaries from `cargo build --locked -p docket-cli`, the same 1600 × 1000 private Sway session, the Field Guide fixture, the same Herdr stub, and the same local Git origin with no GitHub connection. The filenames and manifest are unchanged. All 38 PNGs match their previous versions byte for byte. #662 changes secondary approval actions; none of the captured states opens that menu. No scratch window remains.

`nice -n 19 env CARGO_BUILD_JOBS=3 RUST_TEST_THREADS=3 scripts/gate.sh` exited 0, including 1,271 window tests and the row-menu keyboard test.

To try the change, narrow the [List pane](evidence/r3-after-dark-list-narrow.png). The status and reason move beneath the ticket title. Click `1 stuck` in the footer: only the failed Field Guide build remains, not the ticket that's finishing up. These captures used synthetic data, not live projects.
