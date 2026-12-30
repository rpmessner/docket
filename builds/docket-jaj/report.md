# Project coordinators in Antigravity

Head `4b5a8031` on `feat/docket-jaj-agy-coordinator`, with main `5847a003` merged. Not pushed.

## What changed

Built the approved **B** picker: **Claude Code** and **Antigravity (agy)** group headings in **Projects → Model defaults → Coordinators**. Claude Code remains the default. Antigravity starts, resumes, and focuses project coordinators through Docket; global and initiative launch paths stay on Claude Code. A missing guard refuses the launch without switching tools or crowding out the footer.

## Captured

Before uses current main `5847a003`; after uses `4b5a8031`. Both builds use the same fictional `orchard` checkout and model list in the normal desktop profile. For the after footer, I saved the agy choice and removed one hook link in the fixture. The bottom 50 pixels match the before controls row exactly at both sizes.

| View | 972 × 595 before / after | 1642 × 685 before / after |
| --- | --- | --- |
| Coordinators picker | [Before](evidence/captured-before-picker-972.png) / [After](evidence/captured-after-picker-972.png) | [Before](evidence/captured-before-picker-1642.png) / [After](evidence/captured-after-picker-1642.png) |
| Project footer | [Before](evidence/captured-before-footer-972.png) / [After](evidence/captured-after-footer-972.png) | [Before](evidence/captured-before-footer-1642.png) / [After](evidence/captured-after-footer-1642.png) |

## Verified

- Ran the actual guard adapter against an inert recording fixture before wiring coordinator launch. In a real agy 1.6.4 coordinator in private Herdr, `git status` ran; bare removal, a push to main, and a pinned merge without Approve were refused. The recording forge received no merge call.
- The coordinator read its role and filed a scratch question. After resume, it received a simulated build report (and read the report file) and the Docket answer notification. Herdr selected the coordinator tab. An Antigravity coordinator also opened the default Claude Code owner-chat terminal without replacing the coordinator.
- Closed the agy terminal in Herdr and resumed from Docket twice. The new terminals used the same conversation ID, the protected record followed the latest terminal, and the coordinator recalled `BLUE SEED TRAY`. The clean-exit regression reproduced before the fix and passed after it. Repeated resume, focus, and all four guard probes on the pinned `d372e042` build after restarting the scratch Herdr core.
- Fixed two regressions found by the gate: the approval-switch path now lives in `docket-platform`, and a non-directory parent where the model record would be no longer blocks the legacy launcher. Other model-record read errors still surface. The boundary test and `coordinator_controls` both pass after the fixes.

## Gate and exact passing checks

**Full gate: failed.** The Rust 1.101.0 gate started on `d372e042`. The subsequent merge into `4b5a8031` changed only `README.md`. The window suite had 1,253 passes and the one known failure, `input_tests::pull_buttons::owner_unfixable_picture_offers_send_back`, with the private data folder. `input_tests::wake::coordinator_controls` passed. Do not record the full gate as a pass.

```sh
nice -n 19 env MISE_DATA_DIR=/home/rpmessner/.local/share/mise MISE_AUTO_INSTALL=false TMPDIR=/var/tmp/docket-jaj-design/tmp XDG_DATA_HOME=/var/tmp/docket-jaj-design/gate-data CARGO_TARGET_DIR=/var/tmp/jaj.g/t CARGO_BUILD_JOBS=3 RUST_TEST_THREADS=3 scripts/gate.sh
```

At final head `4b5a8031`, I separately reran the first three steps and the focused regression. I also ran every later step that the workspace failure stopped. Each command below passed in full, with the same exported environment as the full gate.

| Result | Command |
| --- | --- |
| Pass | `nice -n 19 /usr/sbin/mise exec -- cargo fmt --all --check` |
| Pass | `nice -n 19 env CARGO_BUILD_WARNINGS=deny /usr/sbin/mise exec -- cargo clippy --workspace --all-targets --all-features --locked` |
| Pass | `nice -n 19 env CARGO_BUILD_WARNINGS=deny /usr/sbin/mise exec -- cargo build --locked -p docket-cli --no-default-features` |
| Pass | `nice -n 19 /home/rpmessner/.cargo/bin/cargo test -p docket-window --locked --lib input_tests::wake::coordinator_controls -- --exact` |
| Pass | `nice -n 19 /usr/sbin/mise exec -- cargo deny --locked check` |
| Pass | `nice -n 19 python3 scripts/lint_floor.py guard/lints.floor.toml Cargo.toml` |
| Pass | `nice -n 19 scripts/guard-text.sh` |
| Pass | `nice -n 19 python3 -m unittest discover -s scripts -p 'test_*.py'` |
| Pass | `nice -n 19 python3 -B -m unittest discover -s scripts/mac` |

The normal desktop build and `docket check` also passed at final head:

```sh
nice -n 19 env TMPDIR=/var/tmp/docket-jaj-design/tmp XDG_DATA_HOME=/var/tmp/docket-jaj-design/visual-data-r3 CARGO_TARGET_DIR=/var/tmp/jaj.g/t CARGO_BUILD_JOBS=3 DOCKET_SOURCE_SHA=$(git rev-parse HEAD) /home/rpmessner/.cargo/bin/cargo build --locked -p docket-cli
docket check
```

Logs: `/var/tmp/docket-jaj-design/gate-d372.log`, `/var/tmp/docket-jaj-design/gate-remainder-d372.log`, `/var/tmp/docket-jaj-design/desktop-final.log`.

## What to try

Open **Projects → Model defaults → Coordinators**, choose a model under **Antigravity (agy)**, and save. Open a project without a coordinator. Click **Start repo coordinator + chat** and look for the `coordinator` tab in Herdr. With a coordinator already running, changing the default doesn’t replace it. Close the agy tab and click **Resume coordinator** to reopen the same conversation. Run guard probes only in a scratch checkout.

Remote request handling shares the direct launcher, but I did not run a second-machine end-to-end check. All scratch windows and terminals from this run are closed.
