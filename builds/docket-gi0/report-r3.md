# docket-gi0: Factory flow

Captured: be9deae9899fab3ef73b23dd4bbf610a43538ae1 0b34fc477e6dd7aa536f29f0b7f99c5504c564cb

Visual change: docket-gi0/graph-1198-dark: All projects Graph can show the factory flow, with 15 live builds across three projects, stage arrows, and owner gates.

Visual change: docket-gi0/graph-658-light: The same flow fits at 658 px. Ticket IDs wrap inside their stage boxes, and both Orchard builds remain visible under Unstaged.

## What changed

- `crates/docket-window/src/graph/factory.rs` adds **Factory flow** to All projects Graph. **Epic map** returns to the same epic map. The ticket graph and epic map continue using their existing data and controls.
- The flow reads `factory/factory.yaml` from the configured Skills checkout. The YAML supplies stages, routes, and gates. The latest stage move in each live build's loop supplies its position, including the source of an off-graph move. A live ticket without a matching stage stays visible under **Unstaged**.
- `crates/docket-core/src/factory.rs`, `doc/loop_record.rs`, and `herdr.rs` expose read-only data for the view. No changes to the factory file, stage writers, persistence, or window control protocol.

## Evidence

- `t752`: `cargo test -p docket-window --locked --offline factory_flow_places_live_builds` failed on the base at `All projects Graph has no Factory flow mode`.
- `t768`: `cargo test -p docket-window --locked --offline graph_` passed 42 tests, including both factory tests and the existing ticket-graph and epic-map tests. `cargo test -p docket-core --locked --offline --lib factory_inventory` passed. It covers a bundled launch, repeated primary tickets, live waits, a coordinator self-build, and the exclusion of scratch, finished, and issue-chat terminals. Focused Clippy and the native binary build passed.
- `t76c`: Private headless Sway captured both commits from the same 15 synthetic builds. In each After window, appending Build → Review moved `har-102` to Review without changing the window PID. The four app PIDs exited and no `gi0-sway-*` runtime remained. No child agents or user windows were opened.
- The four PNGs and `manifest.json` are under `builds/docket-gi0/evidence/`. The crops match the picked pane dimensions after removing the tab bar. The baseline displays stage counts on epic cards when the passive Herdr feed is available, so its Relay card extends below the fixed Before crop. The After crops contain all 15 builds.

### Pixel differences: graph-1198-dark

`magick compare -metric AE` returned `3502.12 (0.00504889)` on the 1198 × 579 pane. **Epic map** replaces the mockup label. Arrows end at measured stage-box bounds, shifting some tips by about a pixel. The YAML adds the research route `Review → Close-out`, rewrapping Other routes. Unstaged says **No matching factory stage** rather than inferring that Orchard is not enrolled.

### Pixel differences: graph-658-light

`magick compare -metric AE` returned `6270.52 (0.0135944)` on the 658 × 701 pane. The header, measured arrow tips, live route, and Unstaged copy differ for the same reasons as wide dark. The row grows four pixels to fit the wrapped Merge approval label and its three IDs, which moves Other routes and Unstaged down.

## Review notes

### Standards

Fixed the use of shared mutable arrow geometry and unchecked pixel arithmetic. The window measures cards through the GPUI entity and uses integer offsets for arrowheads. The mode table is separate from the existing graph gesture machine. No open Critical or Important findings. Did not review the archive prototype as production code.

### Spec

The two rendered widths show 11 stage boxes, all 15 fixture IDs, three owner-gate diamonds, the off-graph source, and both Unstaged tickets. The path in and out preserves the epic map. The native append check proves the refresh without a restart. No open Critical or Important findings. Machine switching and browser workflows were not part of the pick.

### Risk

The safety fact is that the flow only reads the existing snapshot and stage feed. It does not write a ticket or loop record, alter a gate, or change what counts as Building elsewhere. The focused Graph suite proves that the existing render paths still behave as before (level 4). The native app proves the new path and live refresh (level 5). A missing Skills checkout leaves the flow definition unavailable rather than inventing routes. No open Critical or Important findings.

### UX critique

- **Hierarchy and density.** The headline and Build count surface the queue first. Other routes wrap below the stage map, leaving every ID visible at both widths.
- **Composition.** Fixed the uneven third row and slanted Publish arrow. The stage columns line up and the Review–Correct arrows stay separate (continuity).
- **Typography and color.** Merge approval and the off-graph note wrap without clipping at 658 px. Sampled muted labels, gate labels, and exception text have at least 5.77:1 contrast on their surfaces. Diamonds and text carry meaning without color.
- **Affordance.** Shortened the filled off-graph chip to the width of its ticket ID. The shared box groups each ticket with its stage (common region). Only the mode buttons look actionable.
- **Usability.** **Epic map** gives a visible exit, and **Unstaged** avoids guessing why a loop lacks a stage. The loop append proved status changes within the view. Brand was not reviewed because the repo has no separate brand tokens for this pane.

## Try it

In the candidate window, choose **All projects → Graph → Factory flow**. Expect tickets inside their stages, with tickets that have no matching stage under **Unstaged**. Select **Epic map** to return. The candidate has not been installed over the owner's window.

This is a native app. No preview unit, web URL, database, browser walkthrough, or browser recording applies. For a private native replay, run the following from the build worktree while it is retained:

```sh
python3 .pi/gi0/capture.py --before .pi/gi0/docket-before --after target/debug/docket --factory ~/dev/utils/skills/factory/factory.yaml --evidence ~/dev/utils/docket/builds/docket-gi0/evidence --debug .pi/gi0 before after
```

The replay seeds the same scratch Git projects, loop logs, and local terminal replies, then exits private Sway after the captures. Capture terminal: `t76c`. No preview left running.

## Final gate

`0b34fc477e6dd7aa536f29f0b7f99c5504c564cb` passed the full gate in `t76b` (exit 0). Ran once from `~/dev/utils/docket`:

```sh
timeout 3600 python3 ~/.agents/skills/dispatch/scripts/closeout.py gate docket-gi0 --gate-timeout 3300 --gate 'nice -n 19 env CARGO_BUILD_JOBS=3 RUST_TEST_THREADS=3 scripts/gate.sh'
```

```text
check_gate docket-gi0: ok
gates fix/docket-gi0-factory-view: ok
```

`builds/docket-gi0/gates.json` records that one command, in order, with exit 0 at the committed tip. The gate read a newer local tracking ref (`679b5741`); the capture and review base remains the launch SHA above. No base was merged here. `docket check` returned valid with no errors and unrelated ticket warnings. The worktree is clean. Coordinator owns publication and any base refresh.
