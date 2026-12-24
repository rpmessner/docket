# docket-1ph.10: restore 1ph.16's timed-out wording, merge main, recapture

Captured: e769b36adc7bb1ba75c977b6ea3916dc81bf6d97 8488665bc3a876fc6820db82d467e507401d94d5

Final HEAD `8488665b`. The final gate passed there.

## What changed

1. **Tab tooltip and footer (`wake.rs`, `window_warning`).** A Timed answer now keeps 1ph.16's naming sentence exactly as on main (`answer_warning`): wide “<title>” may not have reached <terminal>, narrow “<title>” → <terminal>?. A refused or failed delivery (Failed, Resending, FailedAgain) keeps the picked sentence, "1 answer was not delivered. Choose Resend on the Review desk." The desk priority row is unchanged: Timed and failed answers both show on it, as t5cg ruled.
   **Mixed case (my choice):** if any timed-out answer is present, the tab and footer use main's own rule for several answers, `answer_warning` with its one counted sentence ("Answers waiting for <project>: n. Choose Resend in Questions."), covering timed and refused alike. The picked sentence appears only when no answer is timed out. I chose this because main collapses several answers into one sentence rather than listing each, and a second paragraph would be new wording nobody picked.
2. **1ph.16 tests.** I restored `input_tests/wake/timeout.rs` to its main version. Two of its three tests I had edited now pass unchanged. **One edit stays:** `a_refused_send_still_warns_and_names_both_but_has_no_row_line` asserts the old tab sentence for a *refused* send ("Answer “…” not delivered to docket-chat (t28). Choose Resend in Questions."). Your step 1 says a refused delivery uses the picked sentence, so that assertion cannot stay; its tab assertion is now the picked sentence, and I added an assertion that `coordinator_warnings` still carries main's sentence. The `DeliveryError::Refused` updates in `input_tests/wake.rs` are kept.
3. **Merge.** `origin/main` is `e769b36a` and contains "Merge pull request #589". The merge (`8488665b`, title as required) was clean with no conflicts.
4. **Recapture.** Before is a separate build of `e769b36a`; After is HEAD `8488665b`. Same fixture, sizes, themes and crop bounds. All 14 PNGs overwrote the old ones with the same names; the manifest is unchanged. Scripts and raw captures: `.pi/r8/`.

## Pixel comparison against the accepted images (`magick compare -metric AE`)

| Crop | After | Before |
| --- | ---: | ---: |
| `single-1198-dark` | 0 | 0 |
| `mixed-1198-dark` | 0 | 0 |
| `single-658-light` | 0 | 0 |
| `mixed-658-light` | 0 | 0 |
| `tooltip-1198-dark` | 2871.78 | 0 |
| `tooltip-658-light` | 2483.79 | 0 |
| `uncertain-1198-dark` (extra) | 0 | 0 |

The only differences are the two After tooltips, and the cause is this round's change, not main. The fixture's stubbed send is classed timed-out, so the tooltip now shows 1ph.16's sentence (wide: “Keep the CSV export in this release?” may not have reached Atlas coordinator (t42); narrow: “…” → Atlas coordinator (t42)?) under the unchanged coordinator line. That is the owner's picked timed-out wording. Both desks, counts and Resend rows match the accepted images byte for byte.

**Gap to note:** the picked failed-delivery tooltip sentence is no longer shown by any capture, because the fixture cannot produce a refused send (only failures before the paste count as refused). Tests assert it (the edited refused-send test, and the earlier tab tests). If you want a picture of it I need a fixture that produces a refused send.

## Gate

`cd ~/dev/utils/docket && timeout 7500 python3 ~/.agents/skills/dispatch/scripts/closeout.py gate docket-1ph.10 --gate-timeout 7200 --gate 'nice -n 19 env CARGO_BUILD_JOBS=3 RUST_TEST_THREADS=3 scripts/gate.sh'` → `gates feat/docket-1ph.10-failed-delivery: ok`, exit 0, at `8488665b`. Before it I ran `cargo test -p docket-window --lib timeout`: 6 of 6 pass.

## Review notes

- **Standards:** the diff this round is one block in `window_warning` and one test. It is fmt- and clippy-clean in the gate. No protected files.
- **Spec:** Timed keeps main's sentence on the tab and footer; refused or failed keeps the picked sentence; the desk row is unchanged. The mixed-case rule is my choice, above.
- **Risk:** the mixed case shows main's counted sentence, which says "Choose Resend in Questions" even though the answers are also on the desk. That wording is main's, left as is.
- **Unverified:** no new test covers a mixed timed-plus-refused tab; I did not add one. The picked failed-delivery tooltip has no capture (see above). Live Herdr delivery was not exercised.

## Try it

Native fixture only; no preview, URL, database, walkthrough or video applies. To replay: from the build worktree run `python3 .pi/delivery-capture.py .pi/r8/docket-after .pi/delivery-pointer .pi/r8/try-mixed 1198 dark mixed` and open `.pi/r8/try-mixed/desk.png` (expect **All decisions · 2** with **Resend** above the ordinary question).
