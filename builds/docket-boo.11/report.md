# Home tests-running design round

[Design and six comparison pictures](design.md). Compare [A](design/A-narrow.png) and [B](design/B-narrow.png) in Finishing up with the Review desk open. I recommend A: it uses the existing status line and leaves the Stuck shelf as the stronger signal.

Captured on private Sway from normal release builds of upstream main `404e9d7f` and the prototype with the same fictional fixture. Checked the labels and lane placement in all six pictures. Pixel comparison confirms A and B differ only on the active status line at both widths. No scratch windows remain.

Throwaway commit `06b4c3ab` on `proto/docket-boo.11-tests-running`; do not merge it. To rerender locally, run `python3 /var/tmp/docket-boo11-private/seed.py`, then `python3 /var/tmp/docket-boo11-private/capture.py A narrow` (use `B` or `before` and `wide` as needed). The prototype stages the outcomes; the build still needs real gate-event matching and clock checks at 45 minutes and two hours.
