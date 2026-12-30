# Home preview: tab selection and fresh captures

Captured: a395423dd399452f81d83648320fc44ebbbfc15a 1be217b216454fa48b5b2880ff5869093a2fc8c2

Home leaves all five ticket-view tabs unselected. The ticket opens Home by command and keeps Board as the first tab, so this round does not add a Home tab. Returning to Board restores its highlight. Both updates from main merged without conflicts.

**Try it:** Run `docket ui send home` in the rebuilt window. The lanes open and Board no longer looks selected. Run `docket ui send board` to check that Board highlights again.

**Verified:** The rendered-frame test first failed with `Home highlights Board`, then passed with all five tabs neutral on Home and Board highlighted on return. `docket check` passed. `nice -n 19 env CARGO_BUILD_JOBS=3 RUST_TEST_THREADS=3 scripts/gate.sh` exited 0 on the final merged head ([gate log](evidence/r3/gate.log)).

**Pictures:** [Seven matched pairs](evidence/r3/manifest.json), including the [busy Home view](evidence/r3/lane-order-after.png). Both binaries use the regular `cargo build --locked -p docket-cli` profile. The private Sway runs verified both source SHAs and started from identical fixture copies with the same isolated endpoints and window sizes. No scratch window remains open.

**Follow-up:** The built-in offscreen `docket ui shot` still captures Board instead of the Home preview. The required pairs use the native window in Sway.
