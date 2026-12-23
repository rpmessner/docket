## Summary

Tickets: docket-gi0
Design: docket-gi0 docket-q-4681e37a19ca16d5 0336b31d67bc70967f2e967642f3337b24ee71a28fb526df508ecc666b5f73b9 Flow map
Visual change: docket-gi0/graph-1198-dark: All projects Graph can show the factory flow, with 15 live builds across three projects, stage arrows, and owner gates.
Visual change: docket-gi0/graph-658-light: The same flow fits at 658 px. Ticket IDs wrap inside their stage boxes, and both Orchard builds remain visible under Unstaged.

All projects → Graph gets a **Factory flow** mode: every live build sits in the stage box its loop records, across projects, with arrows between stages, the other allowed routes listed underneath and your gates (Go, Design pick, Approve PR) marked with a diamond. A build with no matching stage shows under **Unstaged**, never hidden. **Epic map** returns to the existing view.

```text
Graph (All projects)
  Epic map            (unchanged)
  Factory flow        crates/docket-window/src/graph/factory.rs
    stages, routes, gates   <- skills factory/factory.yaml
    each live build         <- the last stage move in its loop record (docket-core factory.rs, loop_record.rs, herdr.rs: read-only)
```

Three differences from the picked pictures, on purpose:

- **Epic map** button where the mockup said "Design mockup": the way back to the old view.
- **Other routes** includes Review → Close-out, which the real factory file has and the mockup left out.
- **Unstaged** says "No matching factory stage" instead of "Orchard isn't on this factory": the window can't tell whether a project isn't on the factory or just has no stage recorded.

## Try it

After install, choose **All projects → Graph → Factory flow**. Running builds sit inside their stages; select **Epic map** to go back. A stage move shows without restarting the window.

## Evidence

- `t752`: `cargo test -p docket-window --locked --offline factory_flow_places_live_builds` failed on the base at `All projects Graph has no Factory flow mode`.
- `t768`: `cargo test -p docket-window --locked --offline graph_` passed 42 tests, including both factory tests and the existing ticket-graph and epic-map tests. `cargo test -p docket-core --locked --offline --lib factory_inventory` passed. It covers a bundled launch, repeated primary tickets, live waits, a coordinator self-build, and the exclusion of scratch, finished, and issue-chat terminals. Focused Clippy and the native binary build passed.
- `t76c`: Private headless Sway captured both commits from the same 15 synthetic builds. In each After window, appending Build → Review moved `har-102` to Review without changing the window PID. The four app PIDs exited and no `gi0-sway-*` runtime remained. No child agents or user windows were opened.
- **Captures:** made-up data (15 builds in three projects), native private headless Sway, cropped to the pane without the tab bar.

Captured: 679b574191c8939b34a607dca786712578865c73 a8ba2471bcb5c33e7419cba22ae31e8c5ee75296

### Pixel differences: graph-1198-dark

`magick compare -metric AE` returned `3502.12 (0.00504889)` on the 1198 × 579 pane. **Epic map** replaces the mockup label. Arrows end at measured stage-box bounds, shifting some tips by about a pixel. The YAML adds the research route `Review → Close-out`, rewrapping Other routes. Unstaged says **No matching factory stage** rather than inferring that Orchard is not enrolled.

### Pixel differences: graph-658-light

`magick compare -metric AE` returned `6270.52 (0.0135944)` on the 658 × 701 pane. The header, measured arrow tips, live route, and Unstaged copy differ for the same reasons as wide dark. The row grows four pixels to fit the wrapped Merge approval label and its three IDs, which moves Other routes and Unstaged down.

The gate (`scripts/gate.sh`) passes at 0b34fc47.

## Merge Danger

**Door:** two-way

**Blast Radius:** graph-view

A new read-only view. It writes no ticket or loop record and changes no gate. Without a skills checkout the flow shows as unavailable rather than inventing routes.

🤖 Generated with [Claude Code](https://claude.com/claude-code)
