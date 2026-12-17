# docket-wjy · Your steps design round

Recommend **Grouped**. Five failures share one count and one visible Resend/Clear pair. The selected row identifies exactly which result the buttons affect. At 1198 the split pane is narrower than at 658; Grouped keeps both open steps and Completed steps visible. Inline trades that space for immediate access to every action.

Design only. Throwaway commit `d14ca97833ad670d044d7c56b4474339b7607a75` on `design/docket-wjy-step-results`, reviewed against `1f3b796e262759a8baf5c5fbc0f505fea23f9df2`. Do not merge. Owner choice: `docket-q-37262d5465bd3c7c`.

## UI and evidence

Folder: `~/dev/utils/docket-stepresults/.pi/design/docket-wjy/`. Local `<option>/<change>-<width>.png` maps to published `<change>-<width>/<option>.png`; today/pileup is the before for failed. Whole Harbor windows, `Request::Shot`, 658×820 and 1198×820. All 18 published blobs matched the local PNGs byte for byte.

- Today: five completed steps say “Done · Failed” with no recovery action.
- Inline: each result has its own failure message, Resend and Clear.
- Grouped: expand one result for its actions; the count covers the list, not the action. No bulk send.
- Failed: the step is done, its result was not delivered. Resent: test-2 reaches t42 and four failures remain. Cleared: test-2 disappears from failures but Completed steps stays at five. Replacement: a separate sixth completion goes straight to the current coordinator t42, leaving the five earlier failures alone.
- During delivery retain Sending/Retrying without actions. Keep Delivery uncertain distinct and non-retryable. No failures left: remove the failure group. Clear needs no new status line.

### Failed · today, Inline, Grouped
Image: https://github.com/rpmessner/docket/blob/05fc5026e8ea07fc43aac476d943447cebaa7a90/docket-wjy/failed-658/today.png?raw=true
Image: https://github.com/rpmessner/docket/blob/05fc5026e8ea07fc43aac476d943447cebaa7a90/docket-wjy/failed-658/inline.png?raw=true
Image: https://github.com/rpmessner/docket/blob/05fc5026e8ea07fc43aac476d943447cebaa7a90/docket-wjy/failed-658/grouped.png?raw=true
Image: https://github.com/rpmessner/docket/blob/05fc5026e8ea07fc43aac476d943447cebaa7a90/docket-wjy/failed-1198/today.png?raw=true
Image: https://github.com/rpmessner/docket/blob/05fc5026e8ea07fc43aac476d943447cebaa7a90/docket-wjy/failed-1198/inline.png?raw=true
Image: https://github.com/rpmessner/docket/blob/05fc5026e8ea07fc43aac476d943447cebaa7a90/docket-wjy/failed-1198/grouped.png?raw=true

### Resent · Inline, Grouped
Image: https://github.com/rpmessner/docket/blob/05fc5026e8ea07fc43aac476d943447cebaa7a90/docket-wjy/resent-658/inline.png?raw=true
Image: https://github.com/rpmessner/docket/blob/05fc5026e8ea07fc43aac476d943447cebaa7a90/docket-wjy/resent-658/grouped.png?raw=true
Image: https://github.com/rpmessner/docket/blob/05fc5026e8ea07fc43aac476d943447cebaa7a90/docket-wjy/resent-1198/inline.png?raw=true
Image: https://github.com/rpmessner/docket/blob/05fc5026e8ea07fc43aac476d943447cebaa7a90/docket-wjy/resent-1198/grouped.png?raw=true

### Cleared · Inline, Grouped
Image: https://github.com/rpmessner/docket/blob/05fc5026e8ea07fc43aac476d943447cebaa7a90/docket-wjy/cleared-658/inline.png?raw=true
Image: https://github.com/rpmessner/docket/blob/05fc5026e8ea07fc43aac476d943447cebaa7a90/docket-wjy/cleared-658/grouped.png?raw=true
Image: https://github.com/rpmessner/docket/blob/05fc5026e8ea07fc43aac476d943447cebaa7a90/docket-wjy/cleared-1198/inline.png?raw=true
Image: https://github.com/rpmessner/docket/blob/05fc5026e8ea07fc43aac476d943447cebaa7a90/docket-wjy/cleared-1198/grouped.png?raw=true

### Replacement · Inline, Grouped
Image: https://github.com/rpmessner/docket/blob/05fc5026e8ea07fc43aac476d943447cebaa7a90/docket-wjy/replacement-658/inline.png?raw=true
Image: https://github.com/rpmessner/docket/blob/05fc5026e8ea07fc43aac476d943447cebaa7a90/docket-wjy/replacement-658/grouped.png?raw=true
Image: https://github.com/rpmessner/docket/blob/05fc5026e8ea07fc43aac476d943447cebaa7a90/docket-wjy/replacement-1198/inline.png?raw=true
Image: https://github.com/rpmessner/docket/blob/05fc5026e8ea07fc43aac476d943447cebaa7a90/docket-wjy/replacement-1198/grouped.png?raw=true

## Delivery findings and proposed flow

The ticket’s diagnosis differs from this base. `docket-core/src/repository/store/steps.rs:194` already reads Config and a fresh Herdr snapshot on each attempt. `Config::notices(...).ticket(...)` respects live ownership and initiative scope before the repo route. `Notice` does not contain `asked_by`. No second paste to a guessed fallback. With fake hc reporting t99 finished and t42 live and labelled for Harbor, completing test-7 produced exactly one send naming that step, to t42, and the real Delivered receipt at both widths.

Today the window keeps `Line` in memory without a destination. `steps.rs::send_step` uses `wake::response` and `wake/receipt.rs`: Sending → Delivered on success, Uncertain on ambiguous send, Retrying on proven refusal with budget (1/2/4 seconds), Failed otherwise. There is no new table or product state change in this round.

Proposed: record the address actually used, not a later route lookup. Claim one attempt per repo + resolved step under lock before sending, shared across senders and destinations. Only proven non-delivery may rearm it. Resend atomically claims Failed → Sending, rechecks the current route and uses the saved outcome, never a private decline reason. Success and ambiguous or interrupted sends must block replay even across restart. Clear dismisses only the failed receipt. Coordinate receipt ownership with docket-f0l. Never reconstruct failures from completed steps alone: old window-only lines may not survive an install and absence of a receipt cannot prove non-delivery.

## Review notes

- Standards: no Critical or Important findings. Test-only module, snapshot flag and isolated fixture; no new dependency, suppression, product FSM or change in wake files.
- Spec: ready for design choice. Both widths and all requested states, plus Clear. Fixed the initial fixture’s confusing “Nothing needs you here” below five failures by retaining an open step; product empty copy remains unchanged. No actions implemented.
- UX: status and error recovery (severity 3 today) addressed by separating completion from delivery and naming the target. Hierarchy, composition and density (2): Inline repeats ten controls and pushes history below the fold in split view. Grouped fixes that at the cost of one extra disclosure click (affordance, 1). No additional typography or semantic color issues observed. Brand lens skipped: no mood, voice or tokens document. Focus, dynamic state and other themes not assessed.
- Risk: no production persistence, API, wire, config or concurrency change. Existing receipt test passed with mock mode off. The single-send probe is not a proof across crashes or concurrent writers. Owner Mac state and cause of the five failures remain unverified. Next: owner choice, then a separate product build and approved Mac check. No scratch terminals or live windows started.

## Final checks

`DOCKET_STEP_SHOTS=$PWD/.pi/design/docket-wjy RUST_TEST_THREADS=4 CARGO_BUILD_JOBS=4 nice -n 19 /usr/sbin/mise exec -- cargo test -p docket-window --locked --lib step_results::pictures`: 1 passed, 0 failed. `wake::steps::receipts`: 1 passed, 0 failed. `cargo fmt --all --check` and base diff `--check` clean. Main checkout `docket check`: valid, no errors, 12 unrelated warnings. No full publication gate requested.
