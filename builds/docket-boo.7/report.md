# docket-boo.7 design round

[Design comparison and ticket checks](design.md). I recommend A: the epic name reads as the page title, even when the lanes are empty. Both options are in `0c0223be` on `proto/docket-boo.7-design`. Reference only; nothing was pushed or built for merge.

**Verified.** Built both binaries with `cargo build -p docket-cli --locked` in the normal dev profile. Captured 12 light-theme pictures in private Sway. For both options, the Home link and Escape restored a nonzero scroll position pixel-for-pixel; Graph opened the same epic and Home returned to it. The fake launcher received Harbor and `--scope hbr-20`. `cargo fmt --all --check`, `git diff --check`, and `docket check` passed, with existing docket warnings. No private window remains.

**Try it.** Run the following with `A` or `B`. It uses the fictional repo and closes the private window after the capture. Open the output file it names to see Tide station rollout:

```sh
python3 /tmp/docket-boo7-private/capture.py ~/.cache/docket-boo7-design/debug/docket A scroll=80 95,482 save=_try
```

The PNG is `/tmp/docket-boo7-private/A-try.png` or `B-try.png`. The real build still needs the picked design, production regression tests, and checks for All projects, narrow and dark layouts, and a real coordinator launch. Unrelated current-main detail: the ticket drawer calls the fixture's merged-but-open child On deck, while Home counts it under Finishing up.
