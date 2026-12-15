# docket-4kb.15 — Direct footer

## Summary

The coordinator’s name now sits beside Focus, Start coordinator or Resume coordinator. Running builds and the limit menu share the right end of a single 44 px panel. Status messages shorten with an ellipsis and expose the full text on hover. At very narrow widths the icons give way to shorter labels. The Rail menu panel holds independent global and project steppers, not single-action menu rows.

The red chip in Direct is **not a button**. As confirmed by t1fx, the old count had no click action. The chip has no hover/pressed face or pointer cursor. Its tooltip points to Decisions → Work approvals → Stuck. The footer can count idle design tickets that Work approvals shows as quiet after PR 236, so the numbers can differ. Send again stays on the cards.

Commits on `feat/docket-4kb.15-footer-direct`:
- `7bc873b4331526985720e4f9def73ab117764a3f` — footer, menu, interactions and offscreen regression tests.
- `7d3c2a9f2b3ebdabf84764e5bfb90a28721bd6d7` — measure reader clearance against the new panel.

- `2775ca29d0f94c1f74b987ca4ee9ed536ee0ff13` — merged integration `1ac434d`. Resolved `input_tests/kit.rs` by keeping the footer fixture and exposing `sample` to sibling tests. Kept PR 241’s icon tests. All six focused footer and kit tests passed.

- `11688710449d53d6fdcae082513d7f80c08a473e` — restored `input_tests::text_target` verbatim from `1ac434d` for the top bar and used it to check stalled text against chip bounds at 240, 658 and 1198 px. Test instrumentation only; no production rendering change. All six rendered images matched the previous captures byte-for-byte.
- `9e52af6a128631feded91d81d094afbbf5c3ad11` — merged `a5f7de3` and reproduced the `Global-+` failure. The ungrouped footer came before the new header group in traversal. The footer now follows the header (group 2), with controls in group 3 and the open limit menu in group 4. The regression test walks back to the selected project, tabs forward through Projects and Focus, opens Build limit with Enter and operates both rows of steppers.

## Evidence

Captured: a5f7de3d12923a8e0ec0ad565f48a89f28c9bf8f 9e52af6a128631feded91d81d094afbbf5c3ad11

Retook all six pairs because the integrated top bar is visible. In every pair, both before and after now show the restyled Local status, the selected alpha tab with an underline, and a Projects menu instead of the repeated project name. The traversal fix itself has no resting visual change.

Whole GPUI windows, same synthetic Rail fixture and isolated Herdr stub on both sides. The before images use integration product code, including attention and none. Each folder under `builds/docket-4kb.15/evidence/` contains `before.png` and `after.png`. Re-rendered the final tip and checked all six after PNGs byte-for-byte. RGB comparisons against the six picked `direct.png` files found these differences:

- `footer-658-well`: footer identical. The selected Your steps tab has a lighter background and a slightly different badge position/height.
- `footer-658-attention`: same tab difference. Herdr offline is amber instead of neutral. Local reads 29+ rather than 32+ because the fixture actually approves three tickets to produce the stalled count.
- `footer-658-none`: same tab difference as well. Footer identical.
- `footer-1198-well`: footer identical. The integrated Hide decisions icon replaces Focus tickets above the board in both before and after.
- `footer-1198-attention`: same icon change, amber offline text and Local count difference. The right-hand overflow count reads 27 instead of 30, with the chevron and badge adjusted to the number.
- `footer-1198-none`: footer identical. Same icon change as well.

No other RGB differences. Narrow windows are 658×580 and wide windows 1198×684.

## Verification and review

- Standards: inspected the diff from `2fd6f308348f421de606d9f0131b70f93299d91e`, separating the integration changes through `a5f7de3` from this build. Reused the existing FSM, kit controls and `kit::menu_panel`. Fixed Clippy findings and removed the obsolete name-only test probe. No protected changes or open findings.
- Spec: fixed narrow overflow and a keyboard focus loss when Clear or a step disabled itself. The first gate exposed a partially scrolled approval target; the test now scrolls it into view before clicking. After integration the reader test expected the old 32 px bar; it now checks the actual eight-pixel inner-edge separation. Both pass. Tested status and action bounds down to 240 px, glyph widths and ellipses with `docket-dnc.37.17` and 160 characters, rendered colours, action dispatch, reload races, errors and keyboard traversal. No Critical or Important findings open.
- Risk: no changes to core, wire formats, public APIs, config schema, persistence or concurrency. Existing limit writes still re-read the current value per click. No change to the rules for eligibility or determining stalled work. Other integrated features were not independently re-reviewed.
- UX critique: no remaining colour or affordance issues in the six rendered footers. Focus and Start have an outline, the menu has a chevron and the smaller red chip reads as a status. The waiting message fits at 658. Amber and red are accompanied by text, not relied on alone. The chip and limit action use the same pairs as the pick (4.86:1 and 11.57:1 respectively). No brand reference supplied.
- Final `CARGO_BUILD_JOBS=2 RUST_TEST_THREADS=2 nice -n 19 scripts/gate.sh` exited 0. Window: 557 passed, 0 failed. Advisories, bans, licenses and sources OK. Lint floor OK (68 entries, 6 crates). Text guard OK (935 tests, 0 expectations). Python: 10 tests OK. `git diff --check` clean. Main checkout `docket check`: valid, no errors, unrelated ticket warnings. Worktree clean. No scratch terminals or live windows started.

## Not verified

No live launcher, owner window or real configuration writes. Tests use scratch settings, fake sessions and offscreen rendering. No browser or service is involved. Publication and ticket close remain with the coordinator.

## Try it

Open the six before/after pairs above. At 658, check that the whole waiting message, red count and Set build limit fit without wrapping. In the native window after the coordinator installs this build, select a running project: Focus should sit beside the name. Open Build limit, Tab through the enabled controls and Shift-Tab back. The menu shows separate Global and Repo rows. Closing it without activating a step leaves both limits alone. On a project without a coordinator, look for Start coordinator. Hover any stalled chip for the path to Stuck.

To replay the offscreen examples from the build checkout: `CARGO_BUILD_JOBS=2 RUST_TEST_THREADS=2 DIRECT_SHOTS="$PWD/.pi/direct" nice -n 19 cargo test -p docket-window --locked direct_footer`. Expect six `frame.png` files under `.pi/direct/footer-*`. Preview unit, launch owner, URL, database seed, walkthrough JSON, recording and video: not applicable to this native build (browser checks: none).
