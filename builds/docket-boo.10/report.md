[Design comparison and six pictures](design.md). I recommend **A**, which puts `Fix round 3 · 4 h` on the status line. B uses a corner badge. Main at `5ba95034` already displays raw time and round facts; the two options change where and how they read.

Captured unmodified main and both options with release builds in private Sway at 1600 × 1000. I checked all six frames and replayed a new stage, a new fix round with a fresh stage entry, and a record missing both fields. Formatting, diff checks and `docket check` passed (existing ticket warnings only). The scratch windows and compositor exited.

To review, open the wide and narrow rows in [the comparison](design.md). The prototype is `6d11c1f2` on `proto/docket-boo.10-stage-time`. Nothing was pushed. The scratch-only capture driver is `/var/tmp/docket-boo10-design-private/capture.py`; pass an output directory to replay the six frames.

Design only. The command, live refresh and ticket-number hover/copy checks remain for the build. The replay did not establish a reset when a round counter changes without a fresh timestamp.
