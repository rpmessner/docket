# One-line footer

Captured: 9d4c274f6ca2c06c0f2a86c626ce7ad56c5a7cfc 04547d4c11531312528fe4cb91a586c667d4811d

## What changed

When Herdr is unavailable, Docket measures the footer with its real font and controls. It uses the longest approved label combination that fits on one row. At 658px the footer shows `Herdr: hc not found`, an icon for Check-ins, and `Running: unknown · Waiting for Herdr`. Hovering each reveals the full label. At 1198px the long Herdr diagnostic keeps the search path and puts the project and approval count in the tooltip. Labels that already fit keep their wording and layout.

At 480px both statuses still show whole words, and shortened text remains selectable. At 240px no complete slot status word fits beside the stalled chip and Limit button in the approved fixture. The full slot status stays in the existing Limit tooltip. The chip, button, and row are unchanged at that width.

The change applies to the local unavailable-Herdr footer. Connected, covered, ended, and coordinator launch controls keep their existing behavior. No slot allocation or limit logic changed.

## Evidence

The native PNG pairs are under `builds/docket-xg4.34/evidence/compare/<fixture>/{before,after}.png`:

| Fixture | What to look for |
| --- | --- |
| `dark-658`, `light-658` | Both statuses are complete phrases. The bottom 50px match the approved One line pictures pixel for pixel in both themes. |
| `dark-900` | Check-ins and the slot status show their full labels. Herdr keeps its short label. |
| `dark-1198-long`, `light-1198-long` | The Herdr label includes `~/.local/bin/hc or on PATH`. The slot status and Check-ins remain in full. |
| `dark-1198-fits`, `light-1198-fits` | The before and after bottom 50px have zero differing pixels in both themes. |

The 658 folders also contain `tooltip-herdr.png`, `tooltip-check-ins.png`, and `tooltip-slots.png`. Both 1198 long folders contain `tooltip-herdr.png`. I checked the captured tooltips for the complete strings, including the project and all three approvals.

The first rendered regression ran on `3dc6286f` with `cargo test -p docket-window --locked one_line_footer_fits_whole_labels -- --nocapture`. It failed because the 478px Herdr diagnostic got a 220px text box at 658px. The native baseline also showed both mid-word cuts. Both results distinguish the bug from a missing label or a failed window launch.

The focused command `cargo test -p docket-window --locked --lib -- footer coordinator start_live_session` passed all 36 tests on the merged tree. The tests cover 240, 480, 658, 900, and 1198px, hover detail, selection at 480px, existing tab order, and the menus. `docket check` in the main checkout returned `valid: true` with unrelated warnings.

## Review findings

- **Standards.** The first full gate caught six regressions in existing coordinator controls. The initial fallback shortened unrelated labels and bypassed text selection. `04547d4c` restricts fitting to the unavailable-Herdr row and keeps shortened text selectable. All six regressions passed on rerun. No lint exceptions or state-machine changes. No open Critical or Important findings.
- **Spec.** The 658 pictures match, the 1198 long label uses the agreed intermediate wording, and each shortened status exposes its full text on hover. The 240 fixture uses the coordinator-approved Limit tooltip fallback. The first full-gate failure log is `builds/docket-xg4.34/gate-fail-1.log`; the final receipt is green.
- **Risk.** No persistence, public API, wire format, or shared configuration changed. Slot allocation is unchanged. The focused tests exercised the existing coordinator and limit actions against the new render path.
- **UX.** The icon-only Check-ins control is less discoverable at 658px, as in the picked picture. It keeps its tooltip, accessible name, and tab stop. The 900px and 1198px layouts restore its label when there is space. Typography and grouping match the 658px pictures. The spacing between the two parts of the footer at 900px differs slightly from the mockup; the content order and controls match. No palette or brand changes.

Not verified: macOS native pixels or keyboard access to the static status tooltips. The scope called for pointer hover; the action buttons retain their keyboard paths. No further code work identified.

## Try it

Open `evidence/compare/dark-658/after.png`, then `tooltip-herdr.png` in the same folder. Compare `dark-1198-long/after.png` to see which parts return at 1198px. To regenerate the native captures while this worktree exists, run from `~/dev/utils/footerline`:

```sh
python3 target/footerline-evidence.py target/debug/docket after "$(mktemp -d)"
```

The script seeds a scratch `harbour-map` repository with three approved tickets and no `hc` in its private home or `PATH`. It starts and stops its own headless Sway compositor. No preview unit, URL, database, browser walkthrough, or video applies to this native check. I confirmed no scratch window, compositor, or pointer helper remains. No interactive test sessions were started.

## Final gate

Passing HEAD: `04547d4c11531312528fe4cb91a586c667d4811d`. Code commits: `1c6c4e1b` and `04547d4c`. Integration merge: `2584fc9e`. SSH fetch returned `Permission denied (publickey)`, so I merged the coordinator's exact pinned SHA from the already-present local tracking ref. The worktree is clean.

```sh
cd ~/dev/utils/docket
timeout 3600 python3 ~/.agents/skills/dispatch/scripts/closeout.py gate docket-xg4.34 --gate 'nice -n 19 env CARGO_BUILD_JOBS=3 RUST_TEST_THREADS=3 scripts/gate.sh'
```

```text
check_gate docket-xg4.34: ok
gates feat/docket-xg4.34-footer-one-line: ok
```

The gate receipt records the command with exit 0; no additional per-path gate was listed in the brief. Finished command terminals for retirement: `t3kq`, `t3ks`, `t3kw`, `t3kz`, `t3m4`, `t3m7`, `t3m8`, `t3mb`, `t3mf`, `t3mh`, `t3mm`, `t3ms`, `t3my`, `t3n1`, `t3n4`, `t3n5`, `t3n6`, `t3n7`, `t3n8`, `t3nk`, `t3nm`, `t3nn`, and `t3np`.
