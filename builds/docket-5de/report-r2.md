# Docket-5de: repo requests menu

## What changed

The top bar now shows one **N repo requests** button instead of a scrolling strip of review buttons. One request uses the singular label, and zero requests leaves no button or divider. The menu opens beneath the trigger and scrolls when the queue is long. Enter or Space opens it, the arrow keys move through the rows, and Escape closes it without moving focus from the trigger. Each row opens the existing review with **Add**, **Decline**, and **Not now**. The change leaves project-chip alignment and the Needs you panel alone.

## Evidence

Captured: b6c30477891ab8c4b84c2d69c0cd3ee0dfb21034 6a5454a4484ea0295d9b060f0b67f9011723cb36

- **RED** (`t49s`): `cargo test -p docket-window --locked repo_request_count_fits_instead_of_clipping_inline_requests` failed at 658 px because it found no single count trigger. The native baseline also clipped the second review button at both widths.
- **GREEN** (`t4ct`, `t4h6`): `cargo test -p docket-window --locked input_tests::topbar` passed 20 tests. `cargo test -p docket-window --locked input_tests::wake::onboarding` passed all three tests, covering Add, Decline, and the stale-request refusal through the menu. The full gate passed these tests again at the tested product head.
- **Pictures:** `evidence/manifest.json` maps all four approved changes to full-window before and after PNGs. I used the same synthetic projects and requests at 1198 px dark and 658 px light. Needs you is visible on both sides. The old build has no menu to open, so its open-state picture shows the review panel reached from the old inline button. The new captures match the prior captures exactly in the first 288 image pixels at all four before and after pairs.
- **Native input:** on headless Sway, Escape closed the menu and both Enter and Space reopened it from the same focus. Down then Enter opened `lookout`; clicking the other row opened `papertrail`. The narrow click-away check on the preceding pin restored the resting top band with zero pixel difference. A separate 480 px check with 49 requests showed the last row after scrolling by keyboard. `after-*-app-shot-recapture.png` also shows the open menu in `docket ui shot`. No owner window was opened, captured, or driven. All scratch window and compositor PIDs exited.

## Review notes

- **Standards:** `docket_fsm::machine!` owns the open/closed transitions. The first Clippy run rejected shared cell ownership for pointer bounds; the window entity now owns the bounds. No open Important or Critical findings.
- **Spec:** The trigger and menu match the picked geometry. In the changed area, the 2× captures differ from the picked pictures by at most 0.35% at a 6% color tolerance. The header frames, focus ring, labels, and light-mode gap beside **Projects** were inspected. Needs you below the header comes from the integration tip. Chip centring, the retired Answered tab, and the wider decisions design were out of scope.
- **Risk:** No request record, decision operation, or wire schema changes. The live `scroll.repos` wire field still exists and reports `[0.0, 0.0]` because the horizontal strip is gone. The onboarding tests and native open-menu capture exercised the paths most likely to regress. Native macOS and assistive technology were not checked.

## Final gate

Tested HEAD: `06503124089ae446ff2a82cf1aead971ac0827fb`. The receipt carries that result to `6a5454a4484ea0295d9b060f0b67f9011723cb36` after a documents-only commit. I did not merge or rerun the gate for this capture refresh. Product commits: `78521dc6`, `9c7767f8`, and `0730a058`. `docket check` returned valid with no errors. The worktree is clean.

```sh
cd ~/dev/utils/docket
timeout 6000 python3 ~/.agents/skills/dispatch/scripts/closeout.py gate docket-5de --gate-timeout 5400 --gate 'nice -n 19 env CARGO_BUILD_JOBS=3 RUST_TEST_THREADS=3 scripts/gate.sh'
```

`t581` exited 0: `check_gate docket-5de: ok` and `gates feat/docket-5de-requests-menu: ok`. `gates.json` records the command and SHA. The tested pin includes #490, which guards test builds against contacting live Herdr, so the gate used the standard command. Earlier isolation attempts failed at the sandbox's ownership or ACL boundaries, not on repo-request behavior. The gate receipt above is the final result.

## Try it

This is a native desktop change. There is no preview unit, URL, database, walkthrough JSON, or recording. To replay the synthetic narrow demo without changing your own Docket state, run from the build worktree:

```sh
REQMENU_CAPTURE_TAG=-recapture python3 target/reqmenu-capture/capture.py after target/debug/docket 658 light 570,32 590,106:review
```

It starts and closes an isolated headless Sway window. Open `evidence/after-658-light-open-recapture.png`: the full count button and both review rows should be visible. The companion `after-658-light-review-recapture.png` shows the existing review for `papertrail`. In a running test installation, press Escape while the menu is open, then Space, and check that the same button reopens it.
