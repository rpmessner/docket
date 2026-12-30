# Home and List agree on Stuck

Captured: fb81d22e720e8006978cd12a60c71b6ca6e37bd4 908afbb5571bcbe563fab39505303f888f6d91c1

Home used a separate read for its cards, and its All projects footer counted only the last selected project. Home now places cards using the same ticket facts and decision as List, Graph, and the reader. Blocked groups use those same decisions. The Home and List footers count the current ticket scope. Clicking `2 stuck` from All projects opens the Stuck filter without switching projects.

The [busy fixture](evidence/r6/lane-order-after.png) now shows `Stuck 2` and `2 stuck`. `atl-101` failed, and `ink-101` has been approved for over two hours. [The native-window check](evidence/r6/native-parity.log) opened List and found both tickets with `2 stuck` still in the footer. The regression tests covered single-project parity, all-project navigation to List, and the Building, Finishing up, On deck, and Blocked lane counts.

## Picture differences from round 5

Recaptured all seven [manifest pairs](evidence/r6/manifest.json) and eight supplemental pairs. Filenames, sizes, themes, and the sample projects are unchanged. Both binaries came from the normal locked Cargo build profile. The private Sway captures used identical copies of the fixture and the same isolated Herdr and forge endpoints.

- The Board screenshots differ only in animated Building icon frames. The no-tickets Board image is pixel-identical.
- Home's lane order, start order, blocked causes, dark, tall, and unreadable-project pictures change only in the footer, from `1 stuck` to `2 stuck`. The 1130 px and 700 px views also reflow neighboring footer controls. The blocked-causes picture still shows the expanded three-ticket group.
- The Herdr-unavailable Home picture now shows `1 stuck` in the footer, matching the approval still known from forge. The first-read picture also shows this footer count while the lanes load.
- The card-detail, empty-lanes, clear, forge-unavailable, and no-tickets Home pictures are pixel-identical. See the [full pixel comparison](evidence/r6/pixel-comparison.txt).

## Verification

`nice -n 19 env CARGO_BUILD_JOBS=3 RUST_TEST_THREADS=3 scripts/gate.sh` passed after merging #668 ([log](evidence/r6/gate.log)). The #669 merge changed only `AGENTS.md` and `docs/coordinator.md`. Both final capture binaries reported their full source SHAs ([log](evidence/r6/capture.log)). `docket check` passed. A fresh fetch confirmed the captured base was still `origin/main`. No private Sway process remains. Nothing was pushed.
