# Review: docket-dnc.18 round 1 (coordinator)

Gate passes after merging main; the live window on the real config matches the mock-up. One Important finding.

1. **Pixel sizes are in the core.** `crates/docket-core/src/graph/dashboard.rs` now exports COLUMN_GAP, CARD_GAP, LINE_HEIGHT, STRIPE_WIDTH, DOT_SIZE, BAR_MAX_FRACTION, BAR_WIDTH and BAR_HEIGHT as f32, used only by `crates/docket-window/src/board.rs`. The core says what is on the board (rows, columns, cards, counts, facts); how big things are drawn is the window's job (AGENTS.md layer rule; spec: "pixel positions are the window's job"). Your report calls this a minor fix; it is the wrong direction. Move every drawing size back into the window crate. If you moved them because the window's lint floor refuses float literals or arithmetic there, do not work around it: send me the exact sites and the lint, as one question. The shell from docket-dnc.7 already draws with sizes in the window crate, so follow its pattern.

One new commit, rerun the gate, write report-r2.md beside the first report (short), then send me its path.
