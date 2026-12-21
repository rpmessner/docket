# docket-xg4.26: Graph for large epics

**Recommend Scan rail.** The labeled counts make Blocked and Building easy to spot without looking at the legend. Zoom stays in the same place at the right edge, and the outlines make Fit nodes look clickable. Caption strip groups the controls more tightly and reduces the edge weight in the fitted map, but its compact counts rely on the legend or tooltip.

Both options show `Epic map`, the full 40-character epic title, and the pager on row one. Row two holds counts and zoom. Both open at `65%`, centered on the two Building and two Blocked tickets. After `Fit`, both show all 40 tickets by ID, with their existing status marks but no titles or labels. Neither changes the pane width. The 658 px opening cuts part of a peripheral column; all four attention nodes are fully visible. Snapping to a column edge would change the approved centering rule and is not part of these options.

## Pictures in evidence order

Local folder: `~/dev/utils/graphfit/.pi/design/docket-xg4.26`.

Shared before: **Open at 658** (`open-658`), today’s Graph with the same fixture. It opens at `39%` and shows `Restore…` in the toolbar.

Image: https://github.com/rpmessner/docket/blob/40efac845c411d46023df0cadb74fe93402efdcd/docket-xg4.26/open-658/before.png?raw=true

### Scan rail (`scan-rail.png`)

Labeled counts on the left, zoom controls at the right edge. Fit cards have a full outline and a left-aligned state mark and ID.

1. Open at 658 (`open-658`)
2. Open at 1198 (`open-1198`)
3. Fit at 658 (`fit-658`)
4. Fit at 1198 (`fit-1198`)

Image: https://github.com/rpmessner/docket/blob/40efac845c411d46023df0cadb74fe93402efdcd/docket-xg4.26/open-658/scan-rail.png?raw=true
Image: https://github.com/rpmessner/docket/blob/40efac845c411d46023df0cadb74fe93402efdcd/docket-xg4.26/open-1198/scan-rail.png?raw=true
Image: https://github.com/rpmessner/docket/blob/40efac845c411d46023df0cadb74fe93402efdcd/docket-xg4.26/fit-658/scan-rail.png?raw=true
Image: https://github.com/rpmessner/docket/blob/40efac845c411d46023df0cadb74fe93402efdcd/docket-xg4.26/fit-1198/scan-rail.png?raw=true

### Caption strip (`caption-strip.png`)

Compact counts with zoom controls beside them. Fit cards have a bottom rule and a centered state mark and ID.

1. Open at 658 (`open-658`)
2. Open at 1198 (`open-1198`)
3. Fit at 658 (`fit-658`)
4. Fit at 1198 (`fit-1198`)

Image: https://github.com/rpmessner/docket/blob/40efac845c411d46023df0cadb74fe93402efdcd/docket-xg4.26/open-658/caption-strip.png?raw=true
Image: https://github.com/rpmessner/docket/blob/40efac845c411d46023df0cadb74fe93402efdcd/docket-xg4.26/open-1198/caption-strip.png?raw=true
Image: https://github.com/rpmessner/docket/blob/40efac845c411d46023df0cadb74fe93402efdcd/docket-xg4.26/fit-658/caption-strip.png?raw=true
Image: https://github.com/rpmessner/docket/blob/40efac845c411d46023df0cadb74fe93402efdcd/docket-xg4.26/fit-1198/caption-strip.png?raw=true

## UX critique

- **Hierarchy:** The title has its own row and both options put the two open-blocker arrows near the center. No issue with the attention nodes competing with the surrounding Done nodes.
- **Composition, minor:** The centered view crops peripheral cards at the edges. Keep the required framing; `Fit` reveals the rest. Fixed the cramped toolbar divider by adding 4 px above the batch actions.
- **Typography:** Both fit the full title at 658 px. Removed an earlier width cap on Caption strip. Opening IDs use the existing monospace face at 10 px; fitted IDs use 9 px in these captures. Fit is for seeing the whole map, not the opening reading view.
- **Color:** Restored the state marks so color isn't the only state cue. On the captured dark surface, ID text contrast is 6.98:1 for Scan rail and 10.17:1 for Caption strip, computed from the theme ink and sampled node fill. Light and high-contrast appearances are unverified.
- **Density, minor:** Caption strip saves space by replacing status names with symbols. Scan rail keeps the names without crowding the 658 px toolbar, which is why I recommend it.
- **Affordance, minor:** The full outline makes Scan rail’s Fit cards easier to recognize as targets than Caption strip’s bottom rule. The percentage is now a readout; `Fit` is a separate button. Focus and pointer interaction need the production window check.
- **Brand:** No separate brand guidance found; both reuse the existing Graph palette, controls, and type.

Separate copy suggestion, not pictured: `Fit all tickets` for the `Fit` tooltip and accessible name.

## Verification and review

- Real native window in private headless Sway, 1× scale, fictional Harbor data only. Baseline built at `793ad202`. `python3 scripts/graph-fit-prototype-capture.py` captured both options from the worktree binary. All nine PNGs have the expected dimensions and match their pinned Git blobs. No capture process or window remains.
- At 658/1198 px, queried window state matched `65%` on opening and `39%`/`47%` after Fit for both options. The next, one-node epic opened at `100%` at both widths. Fit was exercised through `docket ui send reset`, the same navigation action as the button, not a pointer click. The title was inspected in the renders and confirmed by OCR at both widths.
- **Standards:** Ready for a throwaway branch. Uses shared Graph marks, colors, controls and layout; no lint exceptions. Reviewed against `793ad202`. No open Critical or Important findings. No production code-quality signoff.
- **Spec:** Ready for the pictured pick. Fixed the early title cap, restored status marks in Fit, and separated the toolbar divider from batch actions. The pager action, layout algorithm, zoom range, and split width are unchanged. The production acceptance suite still needs input coverage, measured ID boxes, larger-than-viewport attention, and the Ready/first-column fallbacks.
- **Risk:** Not triggered: no persistence, wire, public APIs, shared config, or concurrency changed. The fixture and options aren't for merging.
- **Source:** `f2e8b16013eec1268618a060f9901c417ed3337f` on `design/docket-xg4.26-graph-fit`; worktree clean. Build command: `env CARGO_TARGET_DIR=.pi/graph-fit-target CARGO_BUILD_JOBS=4 nice -n 19 /usr/sbin/mise exec -- cargo build --locked -p docket-cli`. No child test sessions. Build terminals `t36g` (initial invocation error), `t36h`, `t36j`, `t36k`, `t36m`, and `t36n` have exited.
- **Gate:** No product gate for mockups. At the committed HEAD, `closeout.py gate docket-xg4.26 --gate '/usr/sbin/mise exec -- cargo fmt --all --check' --gate 'git diff --check 793ad20291e89ba9098e58b966c2a83f140f1ef5 HEAD'` returned `check_gate docket-xg4.26: ok` and `gates design/docket-xg4.26-graph-fit: ok`. Offline `docket check` in the ticket repo returned `valid: true` with zero errors.

Design pack: `builds/docket-xg4.26/evidence/design-pack.md`. Mockups only; no live Try it and no product publication.
