See [design.md](design.md) for two native Home proposals and the 1600 px light-theme comparisons. I recommend B with A's explicit counts on blocker rows.

The native prototype built with `cargo build -p docket-cli --locked -j 4`. I captured it and unmodified main in a private Sway session with invented projects. In B, I opened the Building overflow and a blocker disclosure and confirmed that both expanded in place.

To review, start with `design/before-board.png`, `design/a-busy.png` and `design/b-busy.png`. Nothing has been installed or pushed. This round does not wire Home to live page data or verify its full keyboard and navigation contract.
