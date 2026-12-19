# docket-a05 report, round 4

Status: **complete**. Both items left from round 3 are done, review findings at Important and above are fixed, and the locked gate passes at HEAD `261b9422f2ca68f0e76cb8971382da72bc52a477`.

Round 3 stopped early without a real reason (context was nowhere near the limit). That was my mistake; this round finished the work.

## What changed this round

- **Relaunch resolves the installed binary the way the CLI's own menu entry does** (`d076b710`). It takes `current_exe()`, strips Linux's ` (deleted)` suffix, then applies the managed-build → `~/.cargo/bin/docket` mapping that `launcher::entry` already used, now extracted and shared by both. The suffix matters because `cargo install` replaces the file under a running window, and the exe link then reads `<path> (deleted)`; I reproduced this before relying on it. Relaunch checks `<path> --version` before the window closes, then waits for the old pid and runs `<path> ui`.
- **`docket ui shot` now shows the dot and card** (`f24d8c1e`). This was a real bug, found by E2E capture: the shot renders a copied shell that dropped the mark. Every shot showed no dot, whatever the live window showed. A new shot test fails without the fix.
- **The mark refreshes on its own** at startup and activation (`086eac90`). It no longer sits behind the update pill's early return, and `update.rs` is back to its base form.
- **The card matches the approved pictures, measured** (`c9c957d8`):
  - dot 8×8 at (108, 10), 9 px inside the Local tab's corner, following the tab;
  - card 300 px wide at (20, 52), with a 13 px header and a full-width 26 px pill;
  - no pill for unknown, as approved;
  - deferred and occluding, so it paints over the board and presses stop at it (it was painting underneath the board).
- **The card is a declared `docket_fsm` machine** (`d5bc084e`): Closed, Open, Failed, with all 15 pairs declared and the relaunch effect applied outside `step`.
- **The CLI warning runs after every non-`ui` command** (`b7aabfdc`), including `question new`, `step create`, `hold`, `check` and `pull show`, which round 3 skipped. These are the commands in the ticket's incident.
- **Format noise removed** (`261b9422`): the Local tab builder keeps its original indentation.

## Evidence

Captured: 5cf1ebd33cd9c206b39aa89dd656e4e6031d1427 b7aabfdc38184f26b8c014a1ca96acc437a9310b

The final HEAD `261b9422` (a formatting-only commit after the captures) was rebuilt and recaptured. Its resting and open views equal the evidence afters at 0 px, with no fuzz.

**Setup.** My own headless sway (`WLR_BACKENDS=headless`) and `env -i` sandboxing:
- XDG dirs and the updater root isolated under `revisionmarker/target/a05`;
- no `hc` on PATH and no session bus;
- made-up data: repo `repo`, made-up revisions `abc1234…` (A) and `def5678…` (B).

Befores come from a tip build (`git archive 5cf1ebd3`). The tip probe equals the approved `before.png` at 0 px, so geometry, theme and data line up exactly. Clicks were real pointer events through a wlr virtual pointer.

**Manifest** (`evidence/manifest.json`), five Marker changes. Diff = pixels that differ from the approved picture (6% fuzz):

| change | after vs approved | what differs |
|---|---|---|
| docket-a05/marker-rest-dark-1198 | 0 | exact |
| docket-a05/newer-dark-1198 | 164 | header text anti-aliasing (sub-pixel), card corner edges |
| docket-a05/newer-dark-658 | 54 | the dot is anchored to the tab corner, per the coordinator's (a), not the picture's straddle |
| docket-a05/older-dark-1198 | 147 | header anti-aliasing; frame 300×94 exact |
| docket-a05/unknown-dark-1198 | 223 | header reads "window unknown" (truthful) where the mockup showed a SHA; frame exact |

**Extras in evidence/, not in the manifest:**
- `before-/after-different-dark-1198.png`: different revisions, card open, with the coordinator's copy and a relaunch pill. No approved picture exists.
- `before-/after-relaunch-failed-dark-1198.png`: the card showing the relaunch error. The window stays open.
- `after-newer-nobadge-dark-658.png`: 658 with the count badge absent; the dot stays on the narrower tab. It uses a config with no repos, so the screen body differs.
- `live-before-relaunch-open.png`, `live-after-relaunch.png`: the live relaunch.

**Live checks** (all real input, at `b7aabfdc` and again where noted):
- **Close:** an outside press closes the card, the dot reopens it, Escape closes it. Each closed state equals the resting capture at 0 px.
- **Relaunch (item 2).** Window A started from the sandbox's installed path with receipt (A, 1). B was then rename-replaced onto that path and receipt (B, 2) written; the old window's exe read `…/target/a05/inst/docket (deleted)`. After a press on "Relaunch to update":
  - the old window exited;
  - the new pid runs `…/target/a05/inst/docket ui`;
  - `docket ui state` reports `source_sha def5678b2c3d4e5f6a70819203b4c5d6e7f80912` with generation 2;
  - the new window's shot equals the cleared before at 0 px, and there were no core dumps.
- **Path used:** `current_exe()` = `…/target/a05/inst/docket (deleted)` → suffix stripped → `…/target/a05/inst/docket`. That path is not a managed build, so it is used as is. A managed build would map to `~/.cargo/bin/docket`. This passed at `c9c957d8` and again at `b7aabfdc`.
- **Relaunch failed:** with a broken binary at the installed path, the press leaves the window open and the card shows the error. Closing and reopening returns to the plain card.
- **CLI warning, live,** window A running, CLI B installed. Each printed exactly one line, `warning: the running docket window is older than this CLI (window abc1234, CLI def5678): relaunch the window`:
  - `ready --json`: exit 0, valid JSON;
  - `check --json`: exit 0, valid JSON;
  - `new … --json` (a record write): exit 0, valid JSON.
- **No false warnings:** CLI B against the relaunched window B, and CLI A against A, print none.
- **Probe cost** (`docket ready`, 5 runs each): about 5 ms with no window and about 6 ms with an answering window, so roughly 1 ms added. A silent window is bounded at 100 ms (the `revision_probe` test).

**A crash in my harness, diagnosed.** One relaunched window segfaulted while shutting down, after a panic at `gpui_platform_linux-0.3.0/src/linux/wayland/client.rs:2122` (`keymap_state.unwrap()` on a Modifiers event with no keymap). Cause: my test `wtype -k Escape` created and destroyed a second virtual keyboard, after which new clients got modifiers without a keymap. After a fresh keyboard, the same binary started cleanly, and the relaunch passed twice with no core dumps. This is not docket code, but GPUI panics on that compositor sequence (discovered work below).

## ux-critique (afters)

Lenses: affordance, color, typography, heuristic evaluation. Visual hierarchy and composition are covered by the measured match to the approved pictures. Brand lens skipped: no mood, voice or tokens docs in this repo.

1. **Relaunch-failed copy** (heuristic 9, severity 2). The error shows a raw absolute path and "--version failed" over two lines. Proposed: "Couldn't relaunch: the installed docket didn't start. Reinstall it, then try again." The copy is the owner's call, so it is not changed.
2. **Dot target** (affordance, Fitts, severity 2). The 8 px dot is the only entry point. Proposed: an invisible 16×16 hit area, pixel-identical at rest. Not built: it would take presses from the tab's top-right corner, which switches machines when grouped.
3. **Keyboard access** (affordance and state, severity 2). The dot can't be focused, and the relaunch pill sets `tab_stop` without a focus handle or an Enter handler. The update pill has all three. Open.
4. **Unknown has no button** (heuristic 3, severity 1). It says "relaunch to check" with no button, as approved.
5. **Color: pass.** Amber appears only for CLI newer, grey otherwise, and the card border follows. **Typography: pass.** The 13 / 12.5 / 10.5 px steps match the approved card.

## Review (diff against 44217cb9, this session, no subagents)

### Standards
- Fixed, Important: the card's state was booleans set from five places. It is now a `docket_fsm` machine (AGENTS.md "State machines").
- Fixed, Important: the revision refresh was coupled to the update pill's early return.
- Fixed, Minor: about 40 lines of rustfmt re-indentation in `machines/view.rs`.
- Open, Minor: SHA validation is now repeated in a fourth place (`docket-wire::read_install_receipt`, next to the CLI receipt module, `docket-core` check-ins and `update.rs`). This was already a repeated pattern here.
- Declined to judge: the `stalled_by_root` extraction in `control.rs`. It was forced by clippy's line limit and doesn't change behavior.

### Spec
- Fixed, Critical: `ui shot` never showed the mark.
- Fixed, Important: the warning skipped the record-writing commands.
- Fixed: the card rendered underneath the board.
- Owner decisions, not defects:
  - the 658 dot position, anchored per the coordinator's (a);
  - the different-revisions copy and its pill;
  - unknown and window newer have no pill (per the pictures);
  - the relaunch-failed copy.
- Open, Minor: the mark refreshes only at startup and activation, the same cadence as the update pill. A window the owner never focuses keeps a stale dot.

### Risk
- **Wire.** `WindowState.generation` is an optional field, and `deny_unknown_fields` applies only to `Request`. Proven by running real binaries:
  - the tip CLI reads a new window's state;
  - the new CLI reads a tip window as generation `None` and doesn't warn.
- **Platform.** `Connection::with_read_cap` is used only by the probe; other reads keep the 10 s bound and writes keep 5 s. The control tests pass in the gate.
- **Launcher.** The entry mapping was extracted with its behavior unchanged; the existing menu-entry tests pass.
- **Unverified:** relaunch on macOS (the app bundle path), and in the owner's real Hyprland session (only the headless sway was used, as the brief requires).

## Remaining and discovered work (for the coordinator to file)
- Keyboard access for the dot and the relaunch pill (critique 3).
- Plain-language relaunch error copy (critique 1, needs the owner).
- Optionally refresh the mark on a timer as well as on activation.
- GPUI 0.3 `wayland/client.rs:2122` panics on a keyboard Modifiers event that arrives before a keymap (third-party).

## Commits this round
d076b710, f24d8c1e, 086eac90, c9c957d8, d5bc084e, b7aabfdc, 261b9422 (on top of round 3's 8e539ddf). The integration tip is still `5cf1ebd3` and is already merged; nothing new to merge.

## Final gate
`flock /tmp/claude-1000/s/154433767668/scratchpad/gate.lock timeout 3600 python3 ~/.agents/skills/dispatch/scripts/closeout.py gate docket-a05 --gate 'nice -n 19 env CARGO_BUILD_JOBS=3 RUST_TEST_THREADS=3 scripts/gate.sh'`, run from the main checkout. `~/.agents/skills/dispatch/scripts/closeout.py` resolves to `~/dev/utils/skills/skills/dispatch/scripts/closeout.py`, so this run also recorded the gate:

    check_gate docket-a05: ok
    gates feat/docket-a05-revision-marker: ok

Passing HEAD: `261b9422f2ca68f0e76cb8971382da72bc52a477`. Recorded gate command list: `nice -n 19 env CARGO_BUILD_JOBS=3 RUST_TEST_THREADS=3 scripts/gate.sh`.

## Try it
No preview or walkthrough: this is the desktop window, not a web app, and browser checks are "None" in the brief. Once the coordinator installs this build under a running older window (`DOCKET_SOURCE_SHA="$sha" cargo install --path crates/docket-cli --locked`, then `docket install-receipt publish "$sha"`):
1. Click into the window. An amber dot appears inside the Local tab's top-right corner.
2. Click the dot. The card shows `window <old> · CLI <new>`, "The CLI is newer than this window." and "Relaunch to update".
3. Press Escape or click elsewhere. The card closes and the dot stays.
4. Reopen and press "Relaunch to update". The window closes and reopens on the new build with no dot, and `docket ui state` shows the new `source_sha`.
5. Before relaunching, run any `docket` command in a terminal. It prints the one warning line on stderr.

## Sessions and processes
No hc terminals or child sessions were started. My scratch processes were stopped and verified gone: headless sway, the `wtype` keyboard and every sandbox docket window. Everything lives under `revisionmarker/target/a05`. The owner's `docket ui` (pid 3908171) was not touched.
