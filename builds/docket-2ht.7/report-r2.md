# Report: docket-2ht.7 (far tab shows both running revisions during an update)

Head: `086d7439` on `feat/docket-2ht.7-far-revisions`. Integration tip merged: `cd47da01` (PR 366) on top of `fe504ca8` (PR 365) and `a354ddea` (PR 364). Design round report kept at `report-design.md`.

## What changed

- **Far snapshot reports the peer's revisions.** `docket_core::remote::Overview.revision` (optional, omitted by older peers): running window SHA (only while a window is open), installed CLI SHA, bounded updater phase, failure stage. The far CLI fills it from `ui::running_sha()`, `docket_wire::SOURCE_SHA` and the updater's `schedule-status.json` (missing file = not enabled).
- **Updater writes the blocker.** `scripts/updater_schedule.py` adds `blocker: fork|hook` to `schedule-status.json` while waiting. No user-visible change by itself.
- **Agreement machine.** `docket_fsm::machine!` `Agreement` in docket-core: Unchecked, Agreed, Different, LastKnownDifferent, Unknown; events FreshMatch, FreshDiff, FreshNoRevision, Lost. Only FreshMatch clears a mismatch; Lost keeps the last-known peer revision.
- **Revision line** under the machine strip (`crates/docket-window/src/machines/revision.rs`). Sub-row per the approved picture: 3px accent, short SHAs, status pill, `Details` disclosure that expands the full revisions in place. Hidden when the revisions agree.
- **Fix for the topbar regression (new in this round).** The line's hit-test labels were bare machine names (`work_mac`) when the state was Unknown. The test helper `hit("work_mac")` matched the line first and clicked the line, not the chip. All revision-line labels now carry a `revision …` prefix (`revision peer`, `revision status`, `revision row`, `revision sha`).

## Topbar regression: diagnosis (corrects my earlier note)

I said the chip click needed an extra paint. That was wrong. Measured at the window seam:

- The chip click switches projects in the **same frame** with the line shown (`all_projects` false, `Ticket scope alpha` visible after one draw), at 1198 and 658 (658 opens Tickets first, as the original test does).
- The failing assertion was the keyboard step after `hit("work_mac")`, not the chip click. The earlier "extra paint" result came from a shifted assertion line.
- Root cause: the duplicate label. Restoring the bare-name label makes the new test fail at `bounds("work_mac").top() < bounds("revision line").top()`. With the prefixed labels it passes.

Kept tests:
- `remote_chip_click_switches_in_one_frame_with_revision_line` (`input_tests/topbar.rs`): shows the line (Unknown, "Version unknown"), asserts `work_mac` resolves to the chip above the line, asserts the chip click switches within one draw, and asserts the line stays. Runs at 1198 and 658.
- The original `remote_machine_pins_all_projects_chip_with_divider` runs **without** the agreed-revision fixture and passes. The agreed fixture is removed.

## Evidence

- Behaviour tests (`input_tests/machines/revision.rs`): hidden when agreed; pinned phrase and short revisions; Details expands full revisions; closed window labelled as CLI; last-known reconnect; version unknown; not-enabled copy; relaunch-pending. All use the prefixed labels.
- Core tests: every transition pair once; only fresh agreement clears; SHA comparison; updater status mapping; missing status file.
- Captures: real whole-window `Request::Shot` renders, made-up machines (`cedar_mac`, `maple_mac`), fictional rail data. Before = integration tip `cd47da01` (no line). After = this branch at the merged head.
- `evidence/manifest.json` has the seven required entries: not-enabled-658-light, ready-658-light, retrying-cli-1198-light, updating-details-1198-dark, version-unknown-658-dark, waiting-hook-1198-dark, waiting-reconnect-658-dark (`before-<view>.png` / `after-<view>.png`).
- The after images match the approved pictures in layout, copy and colour.

### Not pictured, follows the pick (coordinator's answer), in `evidence/not-pictured/`

1. Window older than installed CLI → **Ready to relaunch** (`ready-older-window-1198-dark.png`). Rows show the running window, then `installed CLI`.
2. Closed window, updater current → CLI label, no pill (`closed-current-1198-light.png`).
3. Updater offline → **Waiting for reconnect** (`offline-updater-658-dark.png`).
4. Rejected / replayed / incompatible → **Version unknown** with SHAs shown (`unverified-658-light.png`).
5. Retrying without a recorded stage → **Retrying** (`retrying-no-stage-658-dark.png`).
6. Revisions agree → line hidden (`agree-1198-dark.png`), matches today.

## Copy flagged earlier (confirmed by coordinator)

- Relaunch-pending note: "Update <sha> is installed on <name>. Click 'Relaunch to update' there to switch."
- Unverified note: "<name>'s updater could not verify its update. Compatible actions stay available."

## Dev builds show "Version unknown" (confirmed by coordinator)

Dev builds without `DOCKET_SOURCE_SHA` have no local SHA, so every far machine shows Version unknown. Installs always set it, so this is expected outside dev builds.

## Review notes

- **Standards**: clippy clean on the workspace with warnings denied. No `#[allow]` or expectations. Text guard passes. `cargo fmt` clean.
- **Spec** (bootstrap.md decisions 5–7, Far tab): full 40-char SHAs only; a closed window is never labelled running; no remote relaunch button; docket-iim's pill untouched.
- **UX**: sub-row matches the approved pictures; Details uses the existing disclosure focus and Tab handling.
- **Risk**: the far side runs new read-only probes (updater status file, window socket). Failures degrade to not-enabled / installed CLI / unverified and never block compatible actions.

## Residual risks and open items

- Never run on a real far machine; the CLI snapshot path is covered by build and review, not a live `hc` run.
- The blocker field has no Python unit test; covered only by the gate's updater tests and code reading.
- Note: the earlier topbar fixture was a symptom fix (agreed revision). The root cause is the label collision, now fixed; the fixture is gone.

## Commits

- `4867b28a` feat: report peer running revisions in the far snapshot
- `d9a4131f` feat: far tab revision line under the machine strip
- `48f8d79e` merge `a354ddea` (PR 364)
- `1e7d2d44` test: revision line behaviour and captures
- `e45b4863` refactor: clippy-clean revision line and snapshot reader
- `0ae6345c` merge `fe504ca8` (PR 365)
- `cd4597d3` test: agreed far build in the remote chip test (superseded)
- `6e14f026` chore: clippy-clean test fixture
- `bf1ec504` fix: namespace revision line hit labels so machine chips stay clickable
- `380dddaa` merge `cd47da01` (PR 366)
- `086d7439` chore: clippy-clean topbar test

## Final gate

`flock /tmp/claude-1000/s/154433767668/scratchpad/gate.lock timeout 3600 python3 ~/.agents/skills/dispatch/scripts/closeout.py gate docket-2ht.7 --gate 'nice -n 19 env CARGO_BUILD_JOBS=3 RUST_TEST_THREADS=3 scripts/gate.sh'`

Result at `086d7439`: exit 0. `check_gate docket-2ht.7: ok`, `gates feat/docket-2ht.7-far-revisions: ok`.

Earlier failing runs kept as evidence: `gate-fail-1.log` (topbar test, before the fix), `gate-fail-2.log` (clippy lint in a test fixture).

Gate recorded for this head: the single gate.sh command above (`gates.json`, tip `086d7439`).

## Try it

- Preview unit: none. GPUI desktop window; no web preview or `devserve` app applies. No server started.
- Walkthrough: not applicable (no browser flow; brief says browser checks: none).
- Evidence: whole-window captures in `evidence/` (before/after pairs and `not-pictured/`).
- Scratch windows: none opened. Child terminals: none started.
