# Link and fold design round

See [design.md](design.md) for the two options and 27 before-and-after captures. I recommend A: the fold arrow stays beside the epic name, and the desk does not need an underline on every destination.

The throwaway prototype is in `e1da927c` on `feat/docket-euh.2-link-folds`. Replay with `python3 /var/tmp/docket-euh.2-link-folds/capture.py before,A,B`. It starts and stops private Sway and uses a fake forge and made-up tickets. Nothing was pushed.

Verified on the native app: mouse folding by heading in A and B, the Board’s Show all / Show fewer, Results and its return link, History, and the pull request reader. The GitHub link was pictured, not opened. All 27 files are 1600 × 900. `cargo build --locked -p docket-cli`, `cargo fmt --all --check`, and `docket check` passed. No scratch window remains.

Keyboard reopening after a mouse fold did not reproduce reliably in the capture driver; keyboard and accessibility verification remain for the picked build. The complete control inventory and the shared-control guard are also implementation work. Results still shows the existing ‹ on Send back, a write action. That button is untouched here and belongs to the approval-menu round.
