# Triage follows the selected project

Triage was building its columns from every active project. First, In turn and Paused now show and count only the selected project. First keeps its machine-wide place numbers. The arrows move a card past its visible neighbor without changing the order of other projects. The dependency strip still names blockers from other projects.

Project switches still restore the destination’s saved finder. If it saved List, the switch opens List; reopen Triage to see that project’s cards. A project with no saved finder stays on Triage and selects one of its own cards.

**Try it:** Run `cargo run --locked -p docket-cli -- ui` from the feature worktree. Open Triage and switch projects; check the three counts, then choose All projects to see the full order. With one project selected, open a blocked card and try the arrows on a First card.

**Checks:** Reproduced the leak in a private Sway window and in a failing window test. The new test covers all five ticket checks. All 14 focused tests, including the saved-finder regression, passed. `cargo test --workspace --locked` passed: 2,834 tests. Formatting, the no-desktop build, `docket check`, lint floor, text guard and both script suites passed. `cargo deny` passed with an existing warning that a patch is now available for the ignored zbus advisory.

**Gate blocker:** `scripts/gate.sh` stops at Clippy. On Rust 1.101, `cargo clippy --workspace --all-targets --all-features --locked --keep-going` produced the same eight diagnostics on an exact archive of `origin/main` and on this branch. See [main](evidence/baseline-clippy.log) and [branch](evidence/branch-clippy.log) logs. No lint findings in the patch.

**Pictures:** [One project before](evidence/one-project-before.png) / [after](evidence/one-project-after.png); [All projects before](evidence/all-projects-before.png) / [after](evidence/all-projects-after.png) (pixel-identical); [project switch](evidence/switch-projects-after.png); [cross-project blocker](evidence/cross-project-blocker-after.png). Both sides use the same fictional Harbor/Orchard fixture and isolated Herdr and forge reads in private Sway at 1600×1000. The chat banner belongs to the fixture on both sides.

Captured: 0ddc08a461cb2481cebf904759532d6debf44149 493093fc3e4e06c6122f84bd75a96603fe8d73af
