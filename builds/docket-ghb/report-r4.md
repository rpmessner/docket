# docket-ghb — integration round 4

Ready to merge. `feat/docket-ghb-owner-steps` is clean at `f9544b774ebd22f80f01454b24e6237f52ed04cf` (parents `d21a369` and split desk `e7dc8a9`). Resolved all six conflicts. No push or PR.

## Five Decisions tabs

Questions, Your steps, Pull requests, Go, Answered. The fixture has counts 1, 6, 1, 3 and 1. Answered keeps its exact parenthesized count when positive and omits it at zero.

- [658 list](steps-final-list-658.png): one line without compact spacing.
- [1198 list](steps-final-list-1198.png) and [default divider](steps-tabs-default-1198.png): the 419px pane originally wrapped Answered. With the approved compact threshold below 490px, all five fit on one line. No label truncation or dropped badges.
- [1198 minimum pane](steps-tabs-minimum-1198.png): dragged the divider to x=898. Answered (1) wraps intact below the first four tabs at 300px and remains clickable.

## Integration checks

The step receipt still reports the saved outcome and send status. When its reason matches the current unresolved route, only the footer explains the connection problem. Other send errors remain on the receipt. The isolated offline test verified a saved Done, Failed receipt, footer status and no sends. Go retains Start coordinator and Choose. Multi-ID ticket tracking came through unchanged.

`scripts/gate.sh` exited 0. All 215 window tests passed, including Steps ↔ Answered, selection and drag safety, offline and retry receipts, and two tickets on one build. Pull-question refusal and unconfigured-repo no-paste tests passed. Text guard: 359 tests, 0 expectations. Python: 10 passed. `git diff --check` clean against both parents. `docket check` valid with only the existing stale Go mark on closed docket-b1n. Rendered via headless GPUI with stubbed hc; no scratch desktop window opened.
