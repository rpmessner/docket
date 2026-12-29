# docket-gi0: Factory flow mockups

**Recommend Stage map.** The Build and Merge approval queues stay visible without growing the diagram, and the arrows show the Review ↔ Correct loop at a glance. Stage board is better if reading every ticket title at once matters more.

Both native mockups use the same 15 live builds across Harbor, Relay, and Orchard. Five are at Build, three are at Merge approval, one moved from Design to Correct off graph, and Orchard's two builds have no stage. Both mark Go, Design pick, and Approve PR as owner gates. Today's Graph is the shared baseline, focused on Harbor's ticket dependencies.

Design pack: `builds/docket-gi0/evidence/design-pack.md`. Published asset folder: `.pi/design/docket-gi0/` in the throwaway worktree.

## Stage map

- `graph-1198-dark`: stage counts, connected main routes, one selected stack, and a separate Unstaged area.
- `graph-658-light`: the same map without horizontal scrolling. Select a stage to see builds and the allowed next moves, including paths omitted from the map.

### `graph-1198-dark`

Image: https://github.com/rpmessner/docket/blob/8cbc6a81f16df818b40f0e66045bca0b771c3018/docket-gi0/graph-1198-dark/before.png?raw=true
Image: https://github.com/rpmessner/docket/blob/8cbc6a81f16df818b40f0e66045bca0b771c3018/docket-gi0/graph-1198-dark/stage-map.png?raw=true

### `graph-658-light`

Image: https://github.com/rpmessner/docket/blob/8cbc6a81f16df818b40f0e66045bca0b771c3018/docket-gi0/graph-658-light/before.png?raw=true
Image: https://github.com/rpmessner/docket/blob/8cbc6a81f16df818b40f0e66045bca0b771c3018/docket-gi0/graph-658-light/stage-map.png?raw=true

## Stage board

- `graph-1198-dark`: all 15 IDs and titles shown at once, with allowed next moves under each stage.
- `graph-658-light`: three phase columns fit without sideways scrolling. The middle column grows with the Build queue, so shorter windows need vertical scrolling.

Image: https://github.com/rpmessner/docket/blob/8cbc6a81f16df818b40f0e66045bca0b771c3018/docket-gi0/graph-1198-dark/stage-board.png?raw=true
Image: https://github.com/rpmessner/docket/blob/8cbc6a81f16df818b40f0e66045bca0b771c3018/docket-gi0/graph-658-light/stage-board.png?raw=true

## Evidence

- `scripts/factory-view-mockup.py` captured six native windows in private headless Sway. ImageMagick confirmed 1198 × 1024 and 658 × 1024. All six local PNGs match the blobs at the pinned `pr-assets` commit.
- In both widths, a Wayland click on **Merge approval** replaced the selected Build stack with the Merge approval stack. OCR confirmed its ticket title appeared and the prior Build title disappeared.
- Both final compositors and all six window PIDs exited. No child agents or preview. Final capture terminal: `t52r`.

## Review notes

**Standards.** No open Critical or Important findings against `40833877aa09603d4933ec455ff2bb578aa23583`. The three-file diff is a debug-only mockup, disabled unless the prototype variables are set. During review, I replaced unchecked layout arithmetic and indexing and stopped dropping fixture I/O errors. Focused Clippy passed without suppressions.

**Spec.** No open Critical or Important findings for the mockup. Both captures show the requested 11 stages, the queues at Build and Merge approval, the owner gates, the off-graph move, and Orchard's Unstaged builds. Fixed the map's third-row alignment and the board's clipping in the pictured narrow frame. Minor: Board's Review destinations wrap, and its phase arrows can be read as transitions. If Board is picked, label the phase arrows as reading order or remove them, keeping route arrows on individual stages.

**Risk.** No product persistence, wire format, shared config, or approval action changes. The capture script isolates HOME, the Wayland socket, and the synthetic Git repos. Real cross-project aggregation, live stage changes, stale-source handling, and keyboard accessibility remain for the product build. Empty, stale, and unavailable states have proposed copy in the design pack, not runtime coverage.

## Final gate

The brief lists no formal gate for this mockup-only round. No `closeout.py gate` receipt was recorded. The throwaway HEAD is `d6d4cdba2bacd135326910c649cc33f1893cb844`. The worktree is clean. No product PR, push, merge, or ticket status change from this build.

Focused verification passed:

```sh
nice -n 19 env CARGO_BUILD_JOBS=4 CARGO_BUILD_WARNINGS=deny /usr/sbin/mise exec -- sh -c 'cargo clippy -p docket-window --locked --offline && cargo build -p docket-cli --locked --offline'
/usr/sbin/mise exec -- cargo fmt --all --check
git diff --check 40833877aa09603d4933ec455ff2bb578aa23583...HEAD
```

`docket check` in the ticket checkout returned `valid: true` with existing unrelated warnings.
