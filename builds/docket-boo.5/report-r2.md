# Home card lanes

Captured: eef5ea3dc9affd0b768b6accd80a50fbaab1678b 87599d0474c5228f83d7635b4d306c32be8e8642

Home uses the same ticket-state and Blocked reads as the CLI. Stuck sits above four equal lanes. Blocked moves under On deck at normal width, and narrow windows stack the lanes. Board remains the first tab.

**Try it:** After relaunching the built window, choose All projects and run `docket ui send home`. Open a `Show N more` link and a Blocked count. Select one project and check that its cards keep their machine-wide queue places without repeating the project name. `docket ui send board` returns to the old Board.

**Verified:** In private Sway with three invented projects, the exact question, step, and pull request opened in Decisions. The terminal button focused a live stopped build but refused it after the terminal disappeared. Copy number copied `atl-102`. Herdr and GitHub outages kept their last reads; Try again recovered both. Simulated input passed the disclosure and Board-return test. `docket check` found no record errors.

**Pictures:** [Seven matched change pairs](evidence/manifest.json). Also see [narrow](evidence/narrow-after.png), [tall](evidence/tall-after.png), [dark](evidence/dark-after.png), [Herdr last read](evidence/herdr-last-after.png), and [GitHub last read](evidence/forge-last-after.png). These are captures of the assigned base and committed head, not prototype images.

**Gate:** `nice -n 19 env CARGO_BUILD_JOBS=3 RUST_TEST_THREADS=3 scripts/gate.sh` exited 0. Clippy, the no-desktop build, workspace tests, dependency checks, and script checks passed. One macOS script test skipped on Linux. No scratch window is left open.
