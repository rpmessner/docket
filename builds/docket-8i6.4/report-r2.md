# docket-8i6.4: Follows

The footer names the selected initiative. Focus targets only its live coordinator. Start and Resume pass `--scope <epic>` without `--pair`. Two coordinators show a recovery instruction instead of a button. Clearing the selection restores the repo controls. The project picker restores the saved selection; it has no new menu items.

Board tiles, lane headings and Work approvals cards show coverage. As agreed with t1fx, the other decision rows and ledger stay unchanged. Without a live repo coordinator, the fallback labels read “No coordinator”, “Ended” and “Two coordinators”. Narrow slots show the first part of the label and keep the full text in the tooltip.

## Evidence

`builds/docket-8i6.4/evidence/manifest.json` lists 11 before/after pairs. Verified all 22 files against this worktree’s captures. Real offscreen GPUI windows, `Request::Shot`, scratch Git repos, fake Herdr and launcher. The before fixture has no initiative links. ImageMagick AE against `pr-assets` commit `e73aaa52aa45103e7f290d844ad26d61ef0878d0`:

| Change | After vs Follows | Before vs today |
| --- | --- | --- |
| line-658: Search archived projects, Focus | 0 pixels differ | 0 |
| line-1198: interrupted imports, Resume coordinator | 0 pixels differ | 0 |
| coverage-658: Review notifications, Start | 0 pixels differ | 0 |
| coverage-1198: release checks, two coordinators | 0 pixels differ | 0 |

The other pairs show each state at the opposite width, two lanes at 658, no repo coordinator at 658 and compact labels at 480. The test also renders Starting at 658 (`.pi/latest/starting-658.png` in this worktree), injecting the pending state returned by the link machine.

## Try it

From `~/dev/utils/docket-initline`:

```sh
out=$(mktemp -d)
nice -n 19 env INITLINE_OUT="$out" CARGO_BUILD_JOBS=3 RUST_TEST_THREADS=3 /usr/sbin/mise exec -- cargo test --locked -p docket-window --lib initline
printf '%s\n' "$out"
```

Expect two passing tests. Compare `coverage-658-after.png` with `absent-658-after.png`, then `compact-480-after.png`. No browser preview, unit, owner, URL, database, walkthrough or video applies to this native window. No scratch terminals or desktop windows were opened.

After the skills launcher from `sk-e21` is installed, select an epic on Board. Check the name before trying Start. Focus should return to that initiative and there should still be only one repo chat. Return to Epic map for the repo line. I did not run a real coordinator; the installed launcher at the start of this build lacked `--scope`.

## Review notes

Reviewed `77056ae8f48a9d3f01ead852116f563c9a156277...HEAD` in this session.

- **Standards:** Reused `coordinator::link`’s `docket_fsm` table. Added the explicit launch/focus effect check in `connection/initiative.rs:303`. No lint exceptions or changes to protected files.
- **Spec:** Fixed the compact layout in `board.rs:69` and `connection/initiative.rs:65`. At 480, the long chips hid ticket numbers and reached into the count columns. The number and chip now wrap separately. The full build count stays visible. No open Important or Critical findings.
- **Risk:** Fixed a transient lookup failure that could remove scopes from later polls. `model.rs:252` now derives the poll list from tickets, not the last successful observation. No persistence, config schema, notice routing or wire changes. `connection/start.rs:240` rechecks the exact scope and identity before dispatch. The rendered test removes the live scope after paint, clicks Focus and verifies the fake launcher never runs despite a live repo. Existing paired-chat tests pass. Real launcher integration and the owner's live trial remain unverified by design.
- **UX, affordance:** Clickability, state visibility, CTA clarity and discoverability pass in the inspected captures. One outlined action sits beside the initiative; a conflict has none. Narrow summaries shorten before ellipsis. Long lane titles still use the existing ellipsis.

## Commits and final gate

- `a6f1df18` batch scoped links
- `3bdb733a` selection, actions, coverage and rendered tests
- `91324b07` narrow labels, refresh and stale-focus checks

`nice -n 19 env CARGO_BUILD_JOBS=3 RUST_TEST_THREADS=3 scripts/gate.sh` exited **0**. Final output excerpts:

```text
test connection::initiative::tests::only_a_unique_live_scope_can_offer_focus ... ok
test input_tests::board_lanes::initline::selection_and_progress ... ok
test input_tests::board_lanes::initline::captures ... ok
test result: ok. 615 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 140.59s
text guard ok (1029 tests, 0 expectations)
Ran 10 tests in 0.278s
OK
Ran 23 tests in 0.005s
OK
```

`git diff --check` clean. Main checkout `docket check`: valid, no errors, unrelated ticket warnings. No push or PR. Coordinator owns publication and the owner trial.
