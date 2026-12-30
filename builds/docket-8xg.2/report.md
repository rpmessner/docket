# Do first design round

Open [design.md](design.md) and compare the **Show the ticket’s cross-project position** pictures for A and B. I recommend B: the position stays visible, and opening it shows which work the ticket would move past.

The worktree holds the fixed-scene prototype in `77fe7e51`. The 21 linked PNGs are native Docket captures at 1600 × 900 in a private Sway session, with synthetic tickets. I inspected the footers and verified each PNG’s dimensions and selected fixture ticket. Both builds succeeded, the 17 `input_tests::approved_work` tests passed, and formatting, `git diff --check` and `docket check` passed (existing ticket warnings only).

The prototype does not save anything. First records, slot policy, the CLI and keyboard interactions are for the implementation round. No preview is left open. Nothing was pushed or filed for owner approval.
