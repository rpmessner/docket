# docket-7h9: Source pane and disclosure polish

## Summary

The source pane no longer draws a blank row for the fence's final newline. This applies when you open **Mermaid code** and when a syntax error opens the source for you. The diagram input and the Markdown file stay unchanged. The disclosure now uses Docket's right and down SVG chevrons in the same centered slot.

Visual change: docket-7h9/drawn-wide: The dark reader shows all three native diagrams with centered, closed disclosures.

Visual change: docket-7h9/drawn-narrow: The light reader shows the same diagrams and disclosures at 658 px window width.

Visual change: docket-7h9/code-open: The open chevron is centered and the source ends after the last code line, below the diagram.

Visual change: docket-7h9/fallbacks: Pending and size-limit states keep the disclosure. A malformed fence shows the diagnostic and source without a blank final row.

## Evidence

Captured: 87e8c8a9b6f5daa20a41e661927cf232ca594e51 45d54aa57a25dc612043178ff15a2b3a347c3d62

[Manifest](evidence/manifest.json): four approved before/after pairs, plus the actor sequence and drawing and stopped states. The before binary came from the cached integration tip; the after binary came from the final merged head. I used a made-up parcel repo in private headless Sway. Each published frame crops to the document reader, excluding the surrounding tab bars and board. The runner closed its own windows and compositors. No test-agent sessions were started.

- The two added rendered-source assertions failed on the old code with `rendered source has an extra final row`. `cargo test -p docket-window --locked --lib input_tests::mermaid` then passed all five tests, including both assertions, after the merge and Clippy follow-up.
- In the prior dark native capture, the painted center of the open chevron was 5 px below the label's center; the closed chevron was 1 px below. On the final dark captures, accent-ink bounds put both chevron centers and the label center at y=448.5 px in the raw window. The four final cropped views also matched the reviewed contact sheet pixel for pixel after the helper extraction.

## Differs from the pictures

- The [wide](evidence/drawn-wide/pictured-vs-native.png) and [narrow](evidence/drawn-narrow/pictured-vs-native.png) comparisons show native routing and palette instead of the CLI layout. Labels and transitions match. The sequence repeats its actors at the bottom, as Mermaid does by default; the mockup omitted those mirrors.
- The [open source comparison](evidence/code-open/pictured-vs-native.png) uses the native disclosure and code well. The diagram remains above the source.
- The [fallback comparison](evidence/fallbacks/pictured-vs-native.png) uses Merman's diagnostic wording. [Drawing](evidence/fallbacks/drawing.png) is a separate frame taken before the regional diagram reaches the output cap. [Drawing stopped](evidence/stopped/after.png) keeps the same disclosure and has no new control. The coordinator approved that copy for the build; the owner has not reviewed it.
- The [actual actor sequence](evidence/real-pack-3/after.png) uses Merman's compatible native SVG emitter because Compact refuses the `actor` declaration. It shows the stick-figure actor, its mirror, and the nested branches with padded participant labels and space above the arrows. The approved mockup used simple participant boxes. Merman and resvg remain the native renderer. No renderer dependency or limit changed in this round.

## Review notes

- **Standards.** Checked the feature diff against `40833877` and the fix from `04b0dd3b`. Renderer state transitions are unchanged. The first gate rejected a Clippy line-count warning in `Reader::card`. Moving chevron drawing to `disclosure_chevron` fixed it without a lint exception. No open Critical or Important finding.
- **Spec.** Both source paths drop the final fence newline in the view, preserving internal lines. The rendered checks and final captures cover the two findings. No open Critical or Important finding.
- **Risk.** No persistence, wire, public API, config, or concurrency change in this round. The input to Merman and the long-source list are unchanged. No open finding.
- **Not verified.** No live macOS check or separate visual scroll-anchor check during render completion. No browser check applies to this native reader.

## Final gate

Fix `320588f3`, integration merge `2c02a4bc`, and Clippy follow-up `45d54aa5`. The worktree is clean. The cached `87e8c8a9` tip merged without conflicts; the reader did not move. No fetch, push, or PR from this build.

From `~/dev/utils/docket`:

```sh
timeout 3600 python3 ~/.agents/skills/dispatch/scripts/closeout.py gate docket-7h9 --gate 'nice -n 19 env CARGO_BUILD_JOBS=3 RUST_TEST_THREADS=3 scripts/gate.sh' --gate-timeout 5400
```

`t5hr` exited 0 at `45d54aa57a25dc612043178ff15a2b3a347c3d62`: `check_gate docket-7h9: ok` and `gates feat/docket-7h9-mermaid: ok`. The [gate receipt](gates.json) uses the configured work branch for its base. The capture baseline above is the integration tip requested for the pictures. The main checkout's `docket check` reported valid with no errors and unrelated warnings.

## Try it

Open [code open](evidence/code-open/after.png) and [syntax error](evidence/fallbacks/after.png). The source box ends one padding space after the last code line, and the open chevron lines up with **Mermaid code**.

To rerun the click in private headless Sway from `~/dev/utils/docket-7h9`, run:

```sh
python3 .pi/mermaid-native/fixture.py
python3 .pi/mermaid-native/capture.py after code-open dark 1198 720 routing.md --binary "$PWD/.pi/mermaid-native/docket-r3-head" --output-root "$PWD/.pi/mermaid-native/try-r3" --click 627 449
```

The command writes `try-r3/code-open/after.png` under `.pi/mermaid-native` and closes the window. This is a native build: no preview unit, URL, database seed, walkthrough JSON, or video applies.
