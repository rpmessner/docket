# Triage project scope after the Home merge

Merged `origin/main` into the feature branch without rebasing. Home still replaces Board. Triage scopes its columns and counts to the selected project, but keeps the machine-wide First places and cross-project blockers. No push.

To try it, run `cargo run --locked -p docket-cli -- ui`. Open Triage, switch projects, and check the three column counts. Select All projects to see the full order. In one project, select a blocked First card and check its Waits for strip and ordering arrows.

All 14 focused tests and all 2,797 workspace tests passed. `docket check` and formatting passed. The gate stops at Clippy on Rust 1.101. With `--keep-going`, [main](evidence/baseline-clippy-r2.log) and [the branch](evidence/branch-clippy-r2.log) reported the same eight diagnostics at the same locations. The gate did not reach its later steps.

[One project before](evidence/one-project-before-r2.png) / [after](evidence/one-project-after-r2.png) · [All projects before](evidence/all-projects-before-r2.png) / [after](evidence/all-projects-after-r2.png) · [Project switch](evidence/switch-projects-after-r2.png) · [Cross-project blocker](evidence/cross-project-blocker-after-r2.png). The All projects pair is pixel-identical. All six pictures use normal dev builds and the same fictional Harbor/Orchard fixture, theme, and isolated Herdr and forge endpoints in private Sway at 1600×1000. The chat banner is part of the fixture. See [manifest.json](evidence/manifest.json).

Captured: 5ba9503463e30d4aba7fbd0091ad83a90ccbd7c4 ec221a24afd29dcb95f0e54f9c1d36192fcfdb4c
