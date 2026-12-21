# docket-7h9: Merge to main and recapture

## Summary

Merged cached `origin/main` at `ebdd0dab` into `feat/docket-7h9-mermaid`. The merge was clean. No Mermaid code or behavior changed in this round. The native Merman/resvg renderer, source drop-down, and fallbacks remain as reviewed in [report-r3.md](report-r3.md).

Visual change: docket-7h9/drawn-wide: The dark reader shows three native diagrams with their disclosures closed.

Visual change: docket-7h9/drawn-narrow: The light reader shows the same diagrams at 658 px window width.

Visual change: docket-7h9/code-open: One click opens source below the drawing with no blank final row.

Visual change: docket-7h9/fallbacks: A pending or oversized diagram keeps the disclosure; a malformed fence shows its diagnostic and source.

## Evidence

Captured: ebdd0daba673438d93aeee15b92ad090c3724963 d8b86b378c94539a60f244bf396179e266dbcd01

I rebuilt both revisions and repeated the captures in private headless Sway with the same made-up documents, widths, heights, and themes. The published frames remain cropped to the document reader. The [manifest](evidence/manifest.json) uses the same filenames and lists four approved changes and three supplemental pictures. No scratch windows, compositors, or test-agent sessions remain.

Compared each new reader crop against its reviewed round-three After with `magick compare -metric AE`:

| After picture | Differing pixels |
| --- | ---: |
| [Drawn wide](evidence/drawn-wide/after.png) | 0 |
| [Drawn narrow](evidence/drawn-narrow/after.png) | 0 |
| [Code open](evidence/code-open/after.png) | 0 |
| [Fallbacks](evidence/fallbacks/after.png) | 0 |
| [Drawing](evidence/fallbacks/drawing.png) | 0 |
| [Stopped](evidence/stopped/after.png) | 0 |
| [Actor sequence](evidence/real-pack-3/after.png) | 0 |

The full-window captures show the incoming footer changes. Above the footer, the only change was a different frame of the existing spinner beside **Building (0)** on the Board, at x=442–453, y=168–179. The exact raw RGB pixel counts in that area were 57 for drawn wide, 55 for code open, and 56 for the actor sequence. The other three full-window pairs had zero differences above the footer. The coordinator approved proceeding with this off-crop timing difference.

## Differs from the pictures

Unchanged from [round three](report-r3.md#differs-from-the-pictures): native routing and palette, default mirrored sequence actors, and Merman diagnostic wording. [Drawing stopped](evidence/stopped/after.png) still uses the copy the owner has not reviewed. The updated reader crops introduce no new difference.

## Review notes

- **Standards:** Inspected the feature diff against `40833877` and the merge delta against the reviewed `45d54aa5`. The reader, source rendering, and state machine files are unchanged in the merge. No open findings.
- **Spec:** All seven reader crops are pixel-identical to the reviewed After set. The native renderer still follows the owner's **Code below diagram** pick. No open findings.
- **Risk:** No feature changes to persistence, wire formats, configuration, or the render worker in this round. The incoming footer work was not independently reviewed here. No live macOS or separate scroll-anchor check; both remain outside this merge verification.

## Final gate

Clean HEAD `d8b86b378c94539a60f244bf396179e266dbcd01`. No fetch, push, or PR from this build. The cached `origin/main` already pointed to the required revision.

From `~/dev/utils/docket`:

```sh
timeout 3600 python3 ~/.agents/skills/dispatch/scripts/closeout.py gate docket-7h9 --gate-timeout 3300 --gate 'nice -n 19 env CARGO_BUILD_JOBS=3 RUST_TEST_THREADS=3 scripts/gate.sh'
```

`t5rs` exited 0: `check_gate docket-7h9: ok` and `gates feat/docket-7h9-mermaid: ok`. See [the gate receipt](gates.json). No retry was needed. `docket check` in the main checkout returned valid with no errors and unrelated warnings.

## Try it

Open [the code-open capture](evidence/code-open/after.png) to see the source below the drawing. To repeat the click in private Sway from `~/dev/utils/docket-7h9`:

```sh
python3 .pi/mermaid-native/fixture.py
python3 .pi/mermaid-native/capture.py after code-open dark 1198 720 routing.md --binary "$PWD/.pi/mermaid-native/docket-r4-head" --output-root "$PWD/.pi/mermaid-native/try-r4" --click 627 449
```

The capture is under `.pi/mermaid-native/try-r4/code-open/after.png`. The script closes the scratch window. No preview unit, URL, database, browser walkthrough, or video applies to this native build.
