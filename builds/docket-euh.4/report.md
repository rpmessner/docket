# Review desk design round

Open [design.md](design.md) and compare the question with its menu open, then the Results card with a comment. I recommend **B**: Chat and ⋯ stay put as the filled button changes. The table links 33 native 1600 × 1000 light-theme pictures, captured from normal builds with synthetic data, private Sway, and isolated Herdr and forge stubs. No scratch windows are open.

In both options I typed and cleared a question, saw no change from the original blank footer after clearing, opened the clear-PR reason preview from the menu by keyboard, saved a Results comment, and triggered chat failure. I inspected the blocked Approve reasons and both menu layouts. `cargo fmt --all --check`, `git diff --check`, and `docket check` passed; no full build gate or production action sweep ran.

Before building, reconcile the clear-PR Send back preview with main's blocker-only rule, and keep the disabled Approve label readable. The retry row and the remaining route checks are called out in [design.md](design.md#ticket-checks).

The prototype is `0bdae143` on `proto/docket-euh.4-desk-button`, for reference only. Nothing was pushed or merged.
