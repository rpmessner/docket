# docket-pos — design round

**Owner picked Lettered** in docket-q-f6e6535cd57b0533 (coordinator confirmation). I recommend it too: the heading carries the full name, and the action stays one line even in the narrow split pane. Mockups only. Discard the prototype; do not merge it.

## Design pack

### Data
Skipped: no table or column changes. A letter identifies a column, not the stored answer.

### State
Skipped: no state machine or decision event changes. Hover and focus use GPUI styles.

### Flows
Skipped: Data and State are both skipped.

### UI
Source: `crates/docket-window/src/questions/design/view.rs` and `view/grid.rs` at `1c1937b2`. The expanded card shows Shared Before, two 35-character options, ordinary Wind charts and 8:1 Waves charts. Loading proposal, Image unavailable, No Before, Neither and answer entry are unchanged.

Folder: `~/dev/utils/docket-pickgrid/.pi/design/docket-pos/`. Local paths are `<option>/<change>.png`; published paths are `<change>/<option>.png`.

- `current` → shared Before for all four changes. Labels spill across columns; hover paints a square wash. The original thumbnail cannot take focus.
- `short` → **Lettered**, all four changes. Match A/B in headings to Pick A/Pick B. Keep the recommended action filled.
- `wrapped` → **Full names**, all four changes. Repeat each full option name inside its button on two or three lines.
- Both proposals keep rounded dark tiles, outline hover and focus instead of repainting the background, and enlarge the center of panoramic previews. The crop omits the ends; open the existing viewer for the full picture.

## Evidence

Twelve whole-window `Request::Shot` captures, synthetic data. Each triplet is current, Lettered, Full names. Verified all 12 local PNGs against the Git blobs at the pinned assets commit.

**658-dark-hover** — Pointer over the first Wind option; compare square fill with rounded outline.

Image: https://github.com/rpmessner/docket/blob/9863dbef37b59050cd7df442f011706dad4e2314/docket-pos/658-dark-hover/current.png?raw=true
Image: https://github.com/rpmessner/docket/blob/9863dbef37b59050cd7df442f011706dad4e2314/docket-pos/658-dark-hover/short.png?raw=true
Image: https://github.com/rpmessner/docket/blob/9863dbef37b59050cd7df442f011706dad4e2314/docket-pos/658-dark-hover/wrapped.png?raw=true

**658-light-rest** — Compare label containment and the dark tile surround in light mode.

Image: https://github.com/rpmessner/docket/blob/9863dbef37b59050cd7df442f011706dad4e2314/docket-pos/658-light-rest/current.png?raw=true
Image: https://github.com/rpmessner/docket/blob/9863dbef37b59050cd7df442f011706dad4e2314/docket-pos/658-light-rest/short.png?raw=true
Image: https://github.com/rpmessner/docket/blob/9863dbef37b59050cd7df442f011706dad4e2314/docket-pos/658-light-rest/wrapped.png?raw=true

**1198-dark-rest** — The split pane gives the grid less width. Full names take three lines; Lettered takes one.

Image: https://github.com/rpmessner/docket/blob/9863dbef37b59050cd7df442f011706dad4e2314/docket-pos/1198-dark-rest/current.png?raw=true
Image: https://github.com/rpmessner/docket/blob/9863dbef37b59050cd7df442f011706dad4e2314/docket-pos/1198-dark-rest/short.png?raw=true
Image: https://github.com/rpmessner/docket/blob/9863dbef37b59050cd7df442f011706dad4e2314/docket-pos/1198-dark-rest/wrapped.png?raw=true

**1198-light-focus** — Press the first Wind preview and move the pointer away. Only the proposals show a focus ring.

Image: https://github.com/rpmessner/docket/blob/9863dbef37b59050cd7df442f011706dad4e2314/docket-pos/1198-light-focus/current.png?raw=true
Image: https://github.com/rpmessner/docket/blob/9863dbef37b59050cd7df442f011706dad4e2314/docket-pos/1198-light-focus/short.png?raw=true
Image: https://github.com/rpmessner/docket/blob/9863dbef37b59050cd7df442f011706dad4e2314/docket-pos/1198-light-focus/wrapped.png?raw=true

## Review notes

- **Standards:** Reviewed against `1c1937b2ec5bd116ee19a7dfde5bf93d5a3cb497`. The prototype's inset moved the test hit marker 3 px, failing `grid_columns`. Moving the marker to the outer tile restored the check without weakening it. This last adjustment is uncommitted in `crates/docket-window/src/questions/design/view.rs`; discard with the worktree. No outstanding blocking findings for the pictures.
- **Spec / UX:** Major typography and composition issue: overlapping labels, fixed in both. Major affordance issue: hover erased the radius and focus was absent, fixed with inset rings. Light-mode Shared Before had weak contrast; both proposals use foreground ink. Minor density cost: wrapped names repeat the headings. No additional hierarchy issue. Brand lens skipped: no brand guide. Image edges are not visible in the enlarged wide previews. No private Mac capture used.
- **Risk:** No persistence or wire changes. The prototype adds a public thread-local capture hook and an environment switch; neither belongs in the product. The normal grid tests passed with the hook idle. Lettered answer submission, keyboard activation and macOS rendering were not verified in this design round.

## Verification and handoff

Throwaway commits `c5a770f9` (fixture) and `0e102148` (proposals). Published captures predate the final hit-marker adjustment. Each capture run passed with its output directory set. Final `cargo test -p docket-window --locked --lib input_tests::design::grid`: **5 passed; 0 failed; 648 filtered out** (no capture directory on this rerun). `git diff --check` clean; main checkout `docket check`: valid, no errors. No full product gate requested. No scratch terminals or live windows started.

Next: implement Lettered separately. Keep letters stable when paging, retain the full option name for accessibility and the recorded answer, and test picking through the real product. No prototype code to publish.
