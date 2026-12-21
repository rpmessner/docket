## Summary

Tickets: docket-7h9
Design: docket-7h9 docket-q-48460bf79ca3ffd4 2c33e4eb1cf603f7f52e768ee37242d9b0157964a220c1bf5afb9c030c821472 Code below diagram
Visual change: docket-7h9/drawn-wide: a Mermaid fence in a document is drawn as a diagram, with a closed "Mermaid code" disclosure under it (1198 dark).
Visual change: docket-7h9/drawn-narrow: the same diagrams at 658 light.
Visual change: docket-7h9/code-open: one click on the disclosure opens the source below the drawing.
Visual change: docket-7h9/fallbacks: a diagram still drawing or over the size limit keeps the disclosure; a malformed fence shows the parser's message and its source.

The document reader draws Mermaid diagrams instead of showing their source.

```text
document reader, ```mermaid fence
  flowchart | sequence | state  -> drawn natively in Rust (merman lays out, resvg paints), off the UI thread
     "Mermaid code" disclosure below the drawing, closed; a click opens the source
  still drawing                 -> "Drawing" with the disclosure
  over the output size limit    -> "Drawing stopped" with the disclosure
  does not parse                -> the parser's message, source open
  any other diagram kind        -> the source, as today
```

The renderer is native Rust, per the owner's answer in docket-q-fbed1e9a78899442; nothing runs a browser or the Mermaid CLI. Two new dependencies in `crates/docket-window/Cargo.toml`: `merman` 0.13.1 and `resvg` 0.49, both with default features off.

Protected file changed: `deny.toml` gains one `skip` entry for `phf_codegen@0.13.1` (build-time only; two of merman's dependencies generate tables with different versions of it). Approved in docket-q-a5eb7c93484af3c2.

## Try it

After this is installed, open a document that has a Mermaid fence, for example a ticket's design pack. You should see the diagram with "Mermaid code" under it; click that and the source opens below the drawing.

## Evidence

Captured: ebdd0daba673438d93aeee15b92ad090c3724963 d8b86b378c94539a60f244bf396179e266dbcd01

- **Before:** the two rendered-source assertions fail with `rendered source has an extra final row`, and a fence shows as source only.
  **After:** `cargo test -p docket-window --locked --lib input_tests::mermaid` passes all five tests.
- After merging `main`, all seven reader crops are pixel-identical to the set reviewed before the merge.
- Pictures are native captures of a made-up repository in a private headless session, cropped to the document reader. Below the table: a real design pack's actor sequence, the Drawing state and the Drawing stopped state.
- Gate: `nice -n 19 env CARGO_BUILD_JOBS=3 RUST_TEST_THREADS=3 scripts/gate.sh`, exit 0 at d8b86b37 on base ebdd0dab.

Differs from the approved pictures, which were drawn with the Mermaid CLI: native routing and palette, the same labels and transitions; sequence diagrams repeat their actors at the bottom, as Mermaid does by default; error text is the native parser's wording. The "Drawing stopped" wording has not been reviewed by the owner.

Not verified: macOS; whether the reader keeps its scroll position while a diagram finishes drawing.

## Merge Danger

**Door:** two-way

**Blast Radius:** document-reader

Every document with a Mermaid fence renders differently. Two new crates enter the build, which lengthens a clean compile. A diagram the native renderer lays out badly still has its source one click away.

🤖 Generated with [Claude Code](https://claude.com/claude-code)
