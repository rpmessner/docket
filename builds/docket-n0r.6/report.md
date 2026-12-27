# docket-n0r.6: settings history and recovery design

## What changed

Fifteen native-window mockups cover seven changes. All use made-up settings and the merged settings screen's typography, colours and controls. The prototype commits are `0e8e341de74abd019280c7664fca5b51afcdf997` and `a119bc20714168b4eefb38b2a2754ca6ec4d7129` on `design/docket-n0r.6-history`, based on `ba5498a3`. No product implementation, push, PR or live preview.

Design pack: `~/dev/utils/docket/builds/docket-n0r.6/evidence/design-pack.md`.
Images: `~/dev/utils/docket-worktrees/docket-n0r.6-history-design/.pi/design/docket-n0r.6/`.

| Change | Option A | Option B |
| --- | --- | --- |
| History | **Recommended:** use the details pane for History, leaving the steps in place. | Put History in a right panel to keep the active settings visible. The two tasks compete for attention. |
| Empty History | Say no versions have been saved, and what will appear after the first save. | — |
| Restore | Preview version 2 as the next save. Version 4 will record what it restored. The History list shows a prior restore as an example of that label. | — |
| Unreadable | Show the age and version of the read-only last good copy. Try again or browse readable history; no Save. | — |
| No good copy | Say everything needs your Approve. Nothing is shown in place of the missing settings. | — |
| Changed elsewhere | Show the refreshed Approve preview and say nothing was saved. Ask which Approve value to keep before enabling Save. | — |
| Updated template | Show the affected project, inherited change and owner-set value that stays before Apply. | — |

The non-History changes have one option each: they reuse the established read-only, history or preview layout. No 800-dark pair; all seven states plus the genuine History choice take 15 images, and a pair would take 17. No standalone success frame, template-entry frame or repeat of the merged loading/save-failure/unsynced states.

## Evidence

- `nice -n 19 env CARGO_BUILD_JOBS=3 CARGO_TARGET_DIR=/var/tmp/docket-n0r.6-history-design/target cargo build -p docket-cli --locked` passed. The capture command `python3 /var/tmp/docket-n0r.6-history-design/capture.py` exited 0 after capturing all 15 frames in private headless Sway. I inspected the crops and confirmed the compositor and all 15 captured clients exited.
- The final crop check (`bash /var/tmp/docket-n0r.6-history-design/check-captures.sh <image-folder>`) confirmed the coordinator/sync line and History control on all eight after frames, December 2026 dates and owner attribution in both History pictures, and consistent Approve copy in the stale preview. I also checked the pressed History state visually.
- `check-mermaid.cjs` rendered all three design-pack blocks under Chromium, exit 0. The statechart model reached 284 states and 943 steps with no failed rule. It checks the proposed flow, not the Rust store.
- `cargo fmt --all --check` and `git diff --check` passed; `docket check` in the main checkout reported valid with unrelated warnings. No product tests or `closeout.py gate`: the brief explicitly says no gate for the throwaway branch and lists no gate command.

## Review notes

- **Standards:** no Important or Critical findings. The frame code is isolated and gated by explicit fixture variables; it defines no runtime transitions. Review caught the reused settings controls still having listeners in the stills; the fixture now suppresses their mutations. The capture run is not a test of the production control wiring.
- **Spec:** all named picture states are present. Review clarified last-good age, the stricter value while a conflict waits, and restore provenance. The production store currently refuses restoring while settings are unreadable. Keep the proposed recovery path browse-only until a trustworthy read and a new preview; do not treat recovery as permission to write. No other scope changes identified.
- **Risk:** no persistence schema, wire format, API or shared config change. The capture explicitly used a private runtime and config. Actual writes, fallback enforcement, sync conflict resolution, template adoption and keyboard behaviour remain unverified; no product code for these was built in this round.
- **UX:** keep the version action near its metadata, distinguish Preview from Save, and use words as well as colour for warnings and disabled actions. No contrast or focus claim beyond the 1600-light stills. Option A avoids showing edit and restore controls at the same time.

Remaining: owner picks A or B for History. Product wiring and interaction verification belong to a later build.

Started terminals `t8mg`, `t8mp`, `t8mx`, `t8n9`, `t8nq`; all exited. No child agents started.

### Prepublish lesson for the coordinator

I replaced some unrequested header chrome while drawing a static fixture, used a made-up author where the setting can only be saved by the owner, and illustrated a second setting in the conflict picture. The correction was verified on the PNGs. For these settings mockups, keep the narrow check in the visual review: `blocks` a missing History/status header, invented author, non-December fixture date or `Your review edit` in the Approve conflict; `passes` the same baseline chrome, December 2026 owner saves labelled “You” and Approve throughout the conflict. A scratch OCR check catches the pictured cases; a standing publish rule would need a coordinator decision and is not filed by this build.

## Pinned pictures

Image: https://github.com/rpmessner/docket/blob/1a88674d6a56854b36b01d70cea924b0ba5aa047/docket-n0r.6/history-1600/before-history-1600.png?raw=true
Image: https://github.com/rpmessner/docket/blob/1a88674d6a56854b36b01d70cea924b0ba5aa047/docket-n0r.6/history-1600/a-history-1600.png?raw=true
Image: https://github.com/rpmessner/docket/blob/1a88674d6a56854b36b01d70cea924b0ba5aa047/docket-n0r.6/history-1600/b-history-1600.png?raw=true
Image: https://github.com/rpmessner/docket/blob/1a88674d6a56854b36b01d70cea924b0ba5aa047/docket-n0r.6/empty-1600/before-empty-1600.png?raw=true
Image: https://github.com/rpmessner/docket/blob/1a88674d6a56854b36b01d70cea924b0ba5aa047/docket-n0r.6/empty-1600/a-empty-1600.png?raw=true
Image: https://github.com/rpmessner/docket/blob/1a88674d6a56854b36b01d70cea924b0ba5aa047/docket-n0r.6/restore-1600/before-restore-1600.png?raw=true
Image: https://github.com/rpmessner/docket/blob/1a88674d6a56854b36b01d70cea924b0ba5aa047/docket-n0r.6/restore-1600/a-restore-1600.png?raw=true
Image: https://github.com/rpmessner/docket/blob/1a88674d6a56854b36b01d70cea924b0ba5aa047/docket-n0r.6/unreadable-1600/before-unreadable-1600.png?raw=true
Image: https://github.com/rpmessner/docket/blob/1a88674d6a56854b36b01d70cea924b0ba5aa047/docket-n0r.6/unreadable-1600/a-unreadable-1600.png?raw=true
Image: https://github.com/rpmessner/docket/blob/1a88674d6a56854b36b01d70cea924b0ba5aa047/docket-n0r.6/no-copy-1600/before-no-copy-1600.png?raw=true
Image: https://github.com/rpmessner/docket/blob/1a88674d6a56854b36b01d70cea924b0ba5aa047/docket-n0r.6/no-copy-1600/a-no-copy-1600.png?raw=true
Image: https://github.com/rpmessner/docket/blob/1a88674d6a56854b36b01d70cea924b0ba5aa047/docket-n0r.6/stale-1600/before-stale-1600.png?raw=true
Image: https://github.com/rpmessner/docket/blob/1a88674d6a56854b36b01d70cea924b0ba5aa047/docket-n0r.6/stale-1600/a-stale-1600.png?raw=true
Image: https://github.com/rpmessner/docket/blob/1a88674d6a56854b36b01d70cea924b0ba5aa047/docket-n0r.6/template-1600/before-template-1600.png?raw=true
Image: https://github.com/rpmessner/docket/blob/1a88674d6a56854b36b01d70cea924b0ba5aa047/docket-n0r.6/template-1600/a-template-1600.png?raw=true
