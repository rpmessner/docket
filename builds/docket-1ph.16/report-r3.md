# docket-1ph.16 report (round 3)

Captured: b0731817059d58c9b8c74145e63ee9b9914a483e ec2d3490442ee55eb220309c768bc6eaa00df3cf

Commits on the branch: e8c504f8 (feature + tests), f65f5ac5 (clippy), ec2d3490 (this round).
Everything from round 2 stands (see `report-r2.md`); this round changes only the warning wording.

## This round
- Wide footer (window ≥ 860 px) reads the full sentence: `“Default map layer” may not have reached docket-chat (t28)`. A narrow window (the 658 picture) keeps `“Default map layer” → docket-chat (t28)?`. The control surface (`coordinator_warnings`) always carries the full sentence.
- The coordinator prefix (`<name> · `) is left out when the one undelivered answer's target already names that coordinator (`docket-chat`, `docket-chat (t28)`, or `(docket-chat)`); with a different coordinator name the prefix stays.
- Files: `wake.rs` (wording, `answer_names`), `connection.rs` (prefix), `input_tests/wake/timeout.rs`.

## Tests, `input_tests/wake/timeout.rs` (all green)
- `a_timed_out_send_names_the_question_and_terminal_and_offers_resend_and_dismiss` — now asserts the full sentence at 1198, the terse form at 658, and the full sentence in `coordinator_warnings`. (It asserted the terse form at both widths before.)
- `the_footer_leaves_out_a_coordinator_prefix_that_repeats_the_target` — new: no prefix for `docket-chat`, prefix kept for `atlas-chat`.
- Unchanged from round 2: `a_refused_send_still_warns_and_names_both_but_has_no_row_line`, `dismiss_clears_the_row_line_the_warning_and_the_mark_without_a_restart`, `resend_from_history_retries_delivery_and_clears_the_line`.
- Honest note: I wrote the wording change and its tests together, then ran them; I did not run the new assertions red against the old code in a separate step.

## Pictures (recaptured at ec2d3490)
`~/dev/utils/docket/builds/docket-1ph.16/evidence/manifest.json`: warning-1198-dark, warning-658-light, history-1198-dark, history-658-light, dismissed-1198-dark, dismissed-658-light (`before.png` = main, `after.png` = head). Private headless Sway, made-up "atlas" data, launcher.json only in the fixture config, tight crops, no header bar. Before frames are the main captures from round 2 (main is unchanged).
- 1198 warning: `“Default map layer” may not have reached docket-chat (t28)`, no repeated prefix.
- 658 warning: `“Default map layer” → docket-chat (t28)?`.

## Gates
- Final gate: `cd ~/dev/utils/docket && timeout 3600 python3 ~/.agents/skills/dispatch/scripts/closeout.py gate docket-1ph.16 --gate-timeout 3300 --gate 'nice -n 19 env CARGO_BUILD_JOBS=3 RUST_TEST_THREADS=3 scripts/gate.sh'` → see result below.
- Recorded gate (HEAD ec2d3490): `(cd ~/dev/utils/docket && python3 ~/dev/utils/skills/skills/dispatch/scripts/closeout.py gate docket-1ph.16 --gate 'nice -n 19 env CARGO_BUILD_JOBS=3 RUST_TEST_THREADS=3 scripts/gate.sh')`.
- clippy (workspace, all targets) clean before the commit.

## Review notes
- Standards: clippy clean, fmt clean, no allows.
- Spec: wording matches the brief at both widths; prefix rule implemented as asked. The prefix is dropped only when the message is the answer warning (starts with `“`) and exactly one answer is undelivered.
- Risk: the terse/full choice uses `narrow_window()` (< 860 px), not measured footer room, so a wide window with a crowded footer could still cut the sentence. Files overlapping docket-xg4.49: only `answered.rs` (round 2), none this round.
- Unverified: the detail-view Dismiss is unpictured; restart forgets the notice (in-memory state, as before).
