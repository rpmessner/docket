# docket-ghb — integration round 5

Ready to merge. `feat/docket-ghb-owner-steps` is clean at `6265eee37ed7561ae6750ac2c8b825338085cda9` (parents `f9544b7` and split desk `d7dc8bf`). No push or PR.

Resolved `view/panes.rs` and `docs/specs/docket.md`. Watched repos use the full width for Pull requests alone, with no step count. Normal repos retain the five tabs and hide the zero Answered count. The spec keeps both the tracked step records and the separate watch-only approval store. Extracted the repo badge click handler and simplified history selection to stay within the lint limit after integration.

`input_tests::wake::watched_repo_with_an_open_step_shows_only_pulls` created an actual open step in an isolated checkout, then loaded it through `watch`. Verified the model skips the step, Pull requests is present, the divider, Your steps and its repo badge are absent, and a direct ShowSteps transition is refused. Normal repo compact and click tests passed; no normal layout change or new captures.

`scripts/gate.sh` exited 0: 220 window tests passed, text guard 365 tests / 0 expectations, 10 Python tests passed. Diff checks clean against both parents. `docket check` valid with the existing stale Go warning on closed docket-b1n. No native scratch window opened.
