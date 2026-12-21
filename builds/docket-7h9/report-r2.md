# docket-7h9: Mermaid in the document reader

## What changed

The local document reader draws Mermaid fences. **Mermaid code** opens the original source below the drawing. A syntax error shows its diagnostic and source without a click. The reader shows separate states for drawing, a size limit, and a stopped render. Ticket bodies, pull-request prose, remote drawers, other fences, and the Markdown files are unchanged.

Merman 0.13.1 provides a maintained native parser and layout engine for flowcharts, state diagrams, and sequence diagrams. Compact SVG is the default. Only a sequence that Merman refuses with `UnsupportedSvgOutputProfile` retries through Merman's compatible SVG emitter. The design pack's `actor` declaration is the tested trigger. Simple participant sequences stay Compact. Both routes use the existing resvg 0.49, with no browser, JS, ELK, legacy layout feature, or rough SVG. The compatible route measures line width, ascent, and descent with the same usvg fonts used for painting.

One worker draws at a time. Input is capped at 32 KiB, 800 model items, and 32 levels of nesting. The cooperative deadline is two seconds. Output is capped at 1 MiB of SVG, 2,048 px on either axis, and 1.5 million pixels per image. A document retains at most 24 million image pixels. Long source panes only shape visible rows. Changing documents cancels the active job and discards its result, even if the next document has a fence at the same index.

## Evidence

Captured: 333b2cb8be7d71d994eeb29c31d0e04ad93fee72 04b0dd3b029499195cf029e0d2a84dd5e66fb8f6

[Manifest](evidence/manifest.json). Six before/after pairs from private headless Sway, using a made-up parcel repo. The current integration tip supplied the before binary; the gated build head supplied the after binary. I inspected the final captures. The capture runner stopped each of its own PIDs. No scratch window or test-agent session remains.

- [Wide dark](evidence/drawn-wide/after.png) and [narrow light](evidence/drawn-narrow/after.png) show the same three diagrams. [Code open](evidence/code-open/after.png) shows the flowchart and its unligated source together after a click.
- [Drawing](evidence/fallbacks/drawing.png) and [completed fallbacks](evidence/fallbacks/after.png) show the pending, too-large, and syntax-error states. The malformed fence reports line 2 and keeps its source open. [Stopped](evidence/stopped/after.png) uses a valid fence that requests an unavailable layout.
- All three actual design-pack fences draw: [old state chart](evidence/real-pack-1/after.png), [new state chart](evidence/real-pack-2/after.png), and [actor sequence](evidence/real-pack-3/after.png).
- In [keyboard](evidence/keyboard/), Enter closed the focused disclosure and Space reopened it. In [navigation](evidence/navigation/after.png), leaving a document with a pending render and opening another took 41 ms across the two window requests in one scratch run. The new document showed its own flowchart.
- Focused test command: `cargo test -p docket-window --locked --lib mermaid`. The disclosure test first failed with `no diagram in the reader`; the design-pack test first failed on the actor fence. The padding test measured 154 px of text in 152 px boxes before the fix. The arrow test measured ink ending at 123 px and the stroke starting at 124 px. The last focused run passed 14 tests. The tests now require at least 16 px total padding in both mirrored participant boxes and at least 2 px above the arrow stroke for solid and dashed examples.

## Differs from the pictures

| Comparison | Visible difference |
| --- | --- |
| [Wide](evidence/drawn-wide/pictured-vs-native.png) and [narrow](evidence/drawn-narrow/pictured-vs-native.png) | Native flowcharts use straight, angled routes instead of the pictured elbows. State boxes are wider, and the native palette uses neutral surfaces with a tinted decision. Node labels and transitions are the same. The sequence is taller: Depot and Courier repeat at the bottom, as Mermaid defaults require. |
| [Code open](evidence/code-open/pictured-vs-native.png) | The live reader sits beside the board in the wide window. The disclosure still opens below the diagram, with literal arrows in the source. |
| [Fallbacks](evidence/fallbacks/pictured-vs-native.png) | This side-by-side shows the completed state. [A separate frame](evidence/fallbacks/drawing.png) shows the regional diagram still drawing before it hits the output limit. The parse diagnostic uses Merman's own wording. |
| [Stopped](evidence/stopped/after.png) | **Drawing stopped** with the same disclosure and no new control. The coordinator approved the wording for the build; the owner has not reviewed this copy. |
| [Actor sequence: before and after](evidence/real-pack-3/code-vs-native.png) | The mockup used participant boxes only. The actual pack adds a stick-figure Reader and nested `alt` and `opt` branches. The full capture shows mirrored actors, padded labels, and space between message text and arrow strokes. A narrower reader can pan the wider diagram without reducing it below the scale floor. |

## Review

- **Standards.** Reviewed against brief base `40833877` and isolated the feature diff against the merged tip `5ee53984`. `crates/docket-window/src/mermaid.rs` declares the render transitions in `docket_fsm`; the reader runs the effects. No open Critical or Important finding. Upstream changes in the integration merge were not reviewed as part of this feature.
- **Spec.** Fixed the actual actor fence, participant padding, and arrow spacing in `crates/docket-window/src/mermaid/native.rs`. Rendered input tests and the Sway captures verify the approved semantic contract. Pixel parity with the Mermaid CLI is not a requirement. No open Critical or Important finding.
- **Risk.** A late job cannot publish into the next document. The cancellation test exercises that exact completion path, and the native navigation check left one document and opened another while drawing. The SVG rasterizer does not resolve embedded or external image references. Merman added 39 active Linux build or runtime packages and 50 lockfile entries. Enabling `parity-svg` added none to either count. Cargo deny passed its advisory, license, and source checks. The only new ban exception is the owner-approved build-time `phf_codegen@0.13.1` entry (`docket-q-a5eb7c93484af3c2`). No open Critical or Important finding. I did not run a live macOS window or a separate visual test for scroll anchoring during completion.

## Final gate

Feature commit `d83dddaf`. The gate passed at `04b0dd3b029499195cf029e0d2a84dd5e66fb8f6` after merging `5ee53984`. The coordinator asked to keep that gated head rather than merge `333b2cb8`; the before binary was built separately from `333b2cb8`. Worktree clean. No push or PR from this build.

Exact command from `~/dev/utils/docket`:

```sh
timeout 3600 python3 ~/.agents/skills/dispatch/scripts/closeout.py gate docket-7h9 --gate 'nice -n 19 env CARGO_BUILD_JOBS=3 RUST_TEST_THREADS=3 PATH=/usr/sbin:/usr/bin:~/.cargo/bin XDG_RUNTIME_DIR=~/dev/utils/docket-7h9/.pi/mermaid-native/gate-run HC_SOCKET=~/dev/utils/docket-7h9/.pi/mermaid-native/gate-run/hc.sock scripts/gate.sh' --gate-timeout 5400
```

Terminal `t555` exited 0: `check_gate docket-7h9: ok` and `gates feat/docket-7h9-mermaid: ok`. [The gate receipt](gates.json) pins the command to that head. The tests in the gate had a private runtime and socket, with no real `hc` on `PATH`. The main checkout's `docket check` returned `valid: true`, no errors, and 15 unrelated warnings. The first commit attempt was blocked pending the owner record for `deny.toml`; the approved retry succeeded without changing the exception.

## Try it

Native only. There is no devserve unit, preview URL, database, browser walkthrough, or video. To repeat the one-click check in private Sway, run this from `~/dev/utils/docket-7h9`:

```sh
python3 .pi/mermaid-native/fixture.py
python3 .pi/mermaid-native/capture.py after code-open dark 1198 720 routing.md --binary "$PWD/.pi/mermaid-native/docket-head" --click 627 449
```

Open [the resulting capture](evidence/code-open/after.png). The return-routing diagram should still be above the original Mermaid source. The script closes the scratch window when the capture ends.
