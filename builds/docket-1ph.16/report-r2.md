# docket-1ph.16 report (round 2): name the question and terminal

Captured: b0731817059d58c9b8c74145e63ee9b9914a483e f65f5ac5705651f1b517e3bd45b9f1db2cb90348
(Pictures were taken at e8c504f8; f65f5ac5 only fixes clippy and moves code, no behaviour change.)

Commits: e8c504f8 (feature + tests), f65f5ac5 (clippy: extract `desk_row`, `dismiss_button`, no `.ok()`).

## What changed
- `docket-core`: `delivery::answer_result` is public, so the window sees `DeliveryError::Uncertain` apart from Refused. Its target is now `name (address)` (e.g. `docket-chat (t28)`), for the asker and coordinator branches. `QuestionNotice::deliver_using` is generic over the error type (core callers unchanged).
- `docket-window/questions.rs`: each notice keeps a `Doubt` (Settled / Timed / Dismissed). `undelivered()` lists unsettled answers with title, target and timed-out flag; `failed_answers` counts them (a Dismissed one drops out). `dismiss_notice`, `timed_out_target`. Resend resets the doubt.
- `wake.rs`: warning for one answer is named: timed out `“Title” → target?`; refused `Answer “Title” not delivered to target. Choose Resend in Questions.`; several keep today's count text. With no coordinator address, a timed-out answer is still named; refused keeps the route text as today.
- `answered.rs`: a timed-out row keeps its columns and gains the line `! May not have reached <terminal> · Resend · Dismiss` (36 px; wide desk layout shows it beside the date). Hit targets `timeout note|resend|dismiss <id>`. `questions/cards.rs`: the answered detail action rail gets Dismiss next to Resend.
- No change to how notices are sent, and none to docket-1ph.10's work.

## Tests (red then green), `input_tests/wake/timeout.rs`
Red first (warning still "Answers waiting for alpha: 1…", no row line/hit targets), now green:
- `a_timed_out_send_names_the_question_and_terminal_and_offers_resend_and_dismiss` (1198 and 658)
- `a_refused_send_still_warns_and_names_both_but_has_no_row_line`
- `dismiss_clears_the_row_line_the_warning_and_the_mark_without_a_restart`
- `resend_from_history_retries_delivery_and_clears_the_line`

## Pictures
`~/dev/utils/docket/builds/docket-1ph.16/evidence/manifest.json` (absolute paths, before = main, after = head): warning-1198-dark, warning-658-light, history-1198-dark, history-658-light, dismissed-1198-dark, dismissed-658-light, each `before.png` / `after.png`. Real build in a private headless Sway, made-up "atlas" data, hc stub whose send exits ambiguously, launcher.json only in the fixture config; Dismiss was clicked with a virtual pointer.
Differences from the mock pictures: the footer now carries the real coordinator prefix (`docket-chat · …`) and the project-tab `!` disappears after Dismiss; the 658 warning still fits (`“Default map layer” → docket-chat (t28)?`).

## Gates
- Final gate (run twice, second at f65f5ac5): `cd ~/dev/utils/docket && timeout 3600 python3 ~/.agents/skills/dispatch/scripts/closeout.py gate docket-1ph.16 --gate-timeout 3300 --gate 'nice -n 19 env CARGO_BUILD_JOBS=3 RUST_TEST_THREADS=3 scripts/gate.sh'` → `gates feat/docket-1ph.16-answer-timeout: ok`. The first run failed on clippy (`Result::ok`, `allow`), fixed in f65f5ac5.
- Recorded gate (passing HEAD f65f5ac5): `(cd ~/dev/utils/docket && python3 ~/dev/utils/skills/skills/dispatch/scripts/closeout.py gate docket-1ph.16 --gate 'nice -n 19 env CARGO_BUILD_JOBS=3 RUST_TEST_THREADS=3 scripts/gate.sh')`.

## Review notes
- Standards: clippy clean (pedantic, no allows); fmt; FSM-style state kept as a small enum. Fixed: too-long functions split.
- Spec: row line, warning wording, Dismiss/Resend in History and detail, refused still counted and named — all covered. Overlap with docket-xg4.49: only `crates/docket-window/src/answered.rs` (row functions); `answered/withdrawn.rs` untouched.
- Risk: the terminal label in notices changed from bare name/address to `name (address)`, so the card text "sent to / not delivered to" changes too. The coordinator branch now does one extra `hc get` for the name. Delivery semantics unchanged.
- Unverified / limits: the delivery state is in memory (as before), so a restart forgets a timed-out notice and its Dismiss. The detail-view Dismiss is built but not pictured or tested. Several timed-out answers show the count text, not a "may not have arrived" count. A click on the footer message does not open History.
- Not mine: test stubs in `input_tests.rs` and `wake.rs` now return `DeliveryError` variants.
