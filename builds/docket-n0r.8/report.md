# docket-n0r.8 — Custom steps, design round

**Option A — Put custom steps in the existing path.** Choose the point in the left-hand settings list; add or edit the command in the pane. The editor changes the draft, not the saved settings. The ticket records what ran, and what stopped. No second option: a separate destinations screen or tabs would duplicate the path the owner already picked.

## Pictures in evidence order

Ten light pictures, captured at 1600px and cropped in matched pairs. Folder: `~/dev/utils/docket-worktrees/docket-n0r.8-steps-design/.pi/design/docket-n0r.8`. The baseline for the first three pairs is Approve, the nearest existing settings row; there is no custom-step entry, editor or field error in the baseline.

| Change | Before → Option A |
| --- | --- |
| `no-steps-1600` | Approve → Before the pull request, no steps yet, **Add a step** |
| `add-step-1600` | Approve → Name, Command and Time limit, with **Add to draft** distinct from **Preview and save** |
| `invalid-field-1600` | Approve → Two saved steps, gray **changed** pill, template reset, visible edit/remove, and a zero-second limit error that keeps the typed values |
| `step-results-1600` | Same **Stalled** ticket drawer without results → After-merge timeout first, successful pre-PR run, earlier pre-PR failure. Each has text, not just a color. |
| `install-instructions-1600` | Read-only Install text → **Install** and **Custom steps** side by side in the path. Under Custom steps, **Replace with a step** is distinct from **Add another step**, which leaves the written install alone. |

Image: https://github.com/rpmessner/docket/blob/f6628a77bdc1694a4420a24912b776cd538abc41/docket-n0r.8/no-steps-1600/before-no-steps-1600.png?raw=true
Image: https://github.com/rpmessner/docket/blob/f6628a77bdc1694a4420a24912b776cd538abc41/docket-n0r.8/no-steps-1600/a-no-steps-1600.png?raw=true
Image: https://github.com/rpmessner/docket/blob/f6628a77bdc1694a4420a24912b776cd538abc41/docket-n0r.8/add-step-1600/before-add-step-1600.png?raw=true
Image: https://github.com/rpmessner/docket/blob/f6628a77bdc1694a4420a24912b776cd538abc41/docket-n0r.8/add-step-1600/a-add-step-1600.png?raw=true
Image: https://github.com/rpmessner/docket/blob/f6628a77bdc1694a4420a24912b776cd538abc41/docket-n0r.8/invalid-field-1600/before-invalid-field-1600.png?raw=true
Image: https://github.com/rpmessner/docket/blob/f6628a77bdc1694a4420a24912b776cd538abc41/docket-n0r.8/invalid-field-1600/a-invalid-field-1600.png?raw=true
Image: https://github.com/rpmessner/docket/blob/f6628a77bdc1694a4420a24912b776cd538abc41/docket-n0r.8/step-results-1600/before-step-results-1600.png?raw=true
Image: https://github.com/rpmessner/docket/blob/f6628a77bdc1694a4420a24912b776cd538abc41/docket-n0r.8/step-results-1600/a-step-results-1600.png?raw=true
Image: https://github.com/rpmessner/docket/blob/f6628a77bdc1694a4420a24912b776cd538abc41/docket-n0r.8/install-instructions-1600/before-install-instructions-1600.png?raw=true
Image: https://github.com/rpmessner/docket/blob/f6628a77bdc1694a4420a24912b776cd538abc41/docket-n0r.8/install-instructions-1600/a-install-instructions-1600.png?raw=true

**Fit with docket-n0r.16.** Install stays where it is and keeps the approved **Always / Only for risky changes / Never** with **Template / Use this** when there is an executable install. Without an install command, its pane still explains why Docket has nothing to run and shows no timing controls. Only the separate Custom steps pane offers to replace written instructions. Until that replacement is saved the text stays “Written in the project’s instructions”; after Save, the existing Install choice controls that one step. Other steps run independently. The implementation must not schedule the replacement twice; the design does not pick a record format or runner wiring.

Copy and save behavior: [design pack](evidence/design-pack.md).

## Review and findings

- **Standards:** The prototype reuses the real settings and drawer styles. Fixed the hidden-row keyboard issue found in review: Up/Down now skips the custom row when the fixture flag is off. The new files render inert fixtures; they add no transitions or effects to the settings machine.
- **Spec:** All six requested states are pictured, plus the written-install case. The timing point comes from the selected pane, not a second selector. Revision fixed two findings: the new row no longer replaces the approved Install row, and the post-merge failed example no longer says Ready. Main’s `drawer.rs::ticket_metadata` uses `graph::display_state`: a claimed ticket (`in_progress`) with an observed empty live-build set is **Stalled**. Main has no separate merged-but-open badge. No stage or release target was added.
- **Risk:** No storage, wire format, API, config or runner changes. The pictures do not verify editing, save, execution, notifications or live ticket status. Build those separately after the owner picks.
- **Visual critique:** Hierarchy and scanning: the current timeout comes first; the older failure is labeled as an earlier attempt. Composition: the editor sits with its own row, and the error sits directly under its field (law of proximity). Typography uses the settings screen’s 16px pane titles and 12px helper text; no new scale. Color: used the theme’s contrast-checked inks and wrote the status on every badge. Density: only three form fields; no repeated timing selector. Affordance and error recovery: local Cancel, visible Edit/Remove, a disabled Apply while invalid, and separate draft/save language; the current settings flow stays familiar (Jakob’s law). Brand lens not applicable: no mood, voice or token document found. Keyboard focus and narrow behavior of the eventual editor were not verified; no alternate narrow design was proposed.

## Verification

Throwaway commits `4abb1346270e2bd84125e117101ba301df7c34c8` and `3411a618f751233fb06baff0fb2bb679755e0b16` on `design/docket-n0r.8-steps`, based on `0d061683ebaf2460c65cac62e08e16584f37658c`. Nothing pushed.

- Built both windows with `nice -n 19 env CARGO_BUILD_JOBS=3 CARGO_TARGET_DIR=/var/tmp/docket-n0r.8-steps-design/target /usr/sbin/mise exec -- cargo build --locked -p docket-cli`; exit 0 and no warnings on the final build.
- `python3 /var/tmp/docket-n0r.8-steps-design/capture.py before step-results` and `python3 /var/tmp/docket-n0r.8-steps-design/capture.py a` exited 0 in private headless Sway. Both ticket captures used an `in_progress` fixture and a recorded empty terminal list at a private socket; OCR and visual inspection confirm **Stalled** in both. The four revised settings pictures show both after-merge rows; their unchanged baseline captures were recropped to match. Button and status labels missed by OCR were checked by eye.
- `/usr/sbin/mise exec -- cargo fmt --all --check`, `git diff --cached --check`, and `docket check` in the main checkout passed. Docket reported pre-existing claim warnings. No product tests or `closeout.py gate`: the brief explicitly marks this as pictures only, no gate.
- Scratch command terminals: `t98t`, `t993`, `t996`, `t99g`, `t99j`, `t99n`, `t99v`, `t99x`, `t99z`, `t9b1`, `t9bg`, `t9bv`, all exited. Private Sway and windows stopped; no preview or Try it.

### Proposed pre-publish check

When a design touches an owner-picked sibling screen, compare the adjacent control against its pinned image, not only against the current base. For a result picture, assert the real drawer status from fixture facts, not from the copy in the new card. This round’s capture now asserts **Stalled** in both ticket frames; sibling-control agreement is a visual review item. No lesson ticket filed from this build.
