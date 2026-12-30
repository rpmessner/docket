# Standalone Questions design round

Open [the design comparison](design.md) and compare the empty, typed and open-menu states. I recommend B. It groups the answer actions and opens ⋯ below the footer, leaving the draft visible. A keeps the Review desk's exact placement.

Reference only: `proto/docket-euh.8-design` at `6aae8e69`. In an isolated fixture, launch that build with `DOCKET_QUESTIONS_PROTOTYPE=A` or `B`, then run `docket ui send questions`, type a draft and open ⋯. Without the flag the build keeps the current standalone layout. Nothing was pushed or proposed for merge.

Verified ten 1600 × 1000 PNGs from private Sway with one fictional Harbor question, isolated Herdr and a stub forge. Mouse open, Escape close and Down reopen worked in both options. The focused `input_tests::needs_you::routes` and `input_tests::card_titles::responses` suites passed (14 tests). `docket check` passed with existing tracker warnings. The scratch windows and core are closed.

The implementation round still needs standalone answer-recording checks, Tab order, other question kinds, and narrow or stacked cards. No standalone answer was submitted in this round.
