# docket-1ph.11: unavailable issue chat mockups

## Options

- **Hide chat, notice at top (recommended).** Remove the unavailable action from each card and put one update notice below the top bar.
- **Disabled chat, notice at bottom.** Keep a disabled **Chat about this** with **Launcher update needed** beside it and put one update notice above the connection footer.

Both notices say: **Issue chat unavailable.** Update Skills to install a newer coordinator-start, then reopen Docket.

Choose **Hide chat, notice at top**. **Accept** and **Approve on Local** keep their positions in the card. The disabled version explains the missing action where you look for it, but adds a 40 px row on the PR card at both widths and takes your eyes from the card to the footer for the fix. The full lens-by-lens review is in [the design pack](evidence/design-pack.md). Notice contrast is 8.45:1 dark and 8.72:1 light. Neither notice looks like an action. The disabled version uses a readable inline reason so it does not rely on dimming alone.

## Capability for the later build

Yes: use the launcher's installer-owned declaration rather than parsing `coordinator-start --help`. The installed launcher here advertises `--issue TICKET`, but the help is human text. The `docket-nwi.35` consumer contract already establishes `~/.config/docket/consumer-contract/launcher.json`; its v1 covers dispatch pickup values and JSON fields, not issue chat. Skills needs to declare issue-chat launch support explicitly after verifying it. The window reads the declaration once at startup without running the launcher. Match the declaration to the effective executable, including configured overrides. Keep ordinary retry for transient failures on a supported launcher and keep focus of a verified live chat independent of launch support. This round does not implement that contract or change Skills.

## Pinned pictures

Source folder: `~/dev/utils/docket-1ph.11-chat-support/.pi/design/docket-1ph.11/`. The coordinator published the images at `92a314f31356a6c7d23f7f0172e66adb4d46c007`. Each option maps to the same six changes: PR 1198 dark, question 1198 dark, PR 658 light, question 658 light, notice 1198 dark, notice 658 light. Before is shared across both options; the notice is new. Each supported card equals its Before image pixel for pixel.

1. PR 1198 dark, Before.
Image: https://github.com/rpmessner/docket/blob/92a314f31356a6c7d23f7f0172e66adb4d46c007/docket-1ph.11/pull-1198-dark/before.png?raw=true
2. PR 1198 dark, hide chat.
Image: https://github.com/rpmessner/docket/blob/92a314f31356a6c7d23f7f0172e66adb4d46c007/docket-1ph.11/pull-1198-dark/hide-chat-top-notice.png?raw=true
3. Question 1198 dark, Before.
Image: https://github.com/rpmessner/docket/blob/92a314f31356a6c7d23f7f0172e66adb4d46c007/docket-1ph.11/question-1198-dark/before.png?raw=true
4. Question 1198 dark, hide chat.
Image: https://github.com/rpmessner/docket/blob/92a314f31356a6c7d23f7f0172e66adb4d46c007/docket-1ph.11/question-1198-dark/hide-chat-top-notice.png?raw=true
5. PR 658 light, Before.
Image: https://github.com/rpmessner/docket/blob/92a314f31356a6c7d23f7f0172e66adb4d46c007/docket-1ph.11/pull-658-light/before.png?raw=true
6. PR 658 light, hide chat.
Image: https://github.com/rpmessner/docket/blob/92a314f31356a6c7d23f7f0172e66adb4d46c007/docket-1ph.11/pull-658-light/hide-chat-top-notice.png?raw=true
7. Question 658 light, Before.
Image: https://github.com/rpmessner/docket/blob/92a314f31356a6c7d23f7f0172e66adb4d46c007/docket-1ph.11/question-658-light/before.png?raw=true
8. Question 658 light, hide chat.
Image: https://github.com/rpmessner/docket/blob/92a314f31356a6c7d23f7f0172e66adb4d46c007/docket-1ph.11/question-658-light/hide-chat-top-notice.png?raw=true
9. Notice under the top bar, 1198 dark.
Image: https://github.com/rpmessner/docket/blob/92a314f31356a6c7d23f7f0172e66adb4d46c007/docket-1ph.11/notice-1198-dark/hide-chat-top-notice.png?raw=true
10. Notice under the top bar, 658 light.
Image: https://github.com/rpmessner/docket/blob/92a314f31356a6c7d23f7f0172e66adb4d46c007/docket-1ph.11/notice-658-light/hide-chat-top-notice.png?raw=true
11. PR 1198 dark, disabled chat.
Image: https://github.com/rpmessner/docket/blob/92a314f31356a6c7d23f7f0172e66adb4d46c007/docket-1ph.11/pull-1198-dark/disabled-chat-footer-notice.png?raw=true
12. Question 1198 dark, disabled chat.
Image: https://github.com/rpmessner/docket/blob/92a314f31356a6c7d23f7f0172e66adb4d46c007/docket-1ph.11/question-1198-dark/disabled-chat-footer-notice.png?raw=true
13. PR 658 light, disabled chat.
Image: https://github.com/rpmessner/docket/blob/92a314f31356a6c7d23f7f0172e66adb4d46c007/docket-1ph.11/pull-658-light/disabled-chat-footer-notice.png?raw=true
14. Question 658 light, disabled chat.
Image: https://github.com/rpmessner/docket/blob/92a314f31356a6c7d23f7f0172e66adb4d46c007/docket-1ph.11/question-658-light/disabled-chat-footer-notice.png?raw=true
15. Notice above the footer, 1198 dark.
Image: https://github.com/rpmessner/docket/blob/92a314f31356a6c7d23f7f0172e66adb4d46c007/docket-1ph.11/notice-1198-dark/disabled-chat-footer-notice.png?raw=true
16. Notice above the footer, 658 light.
Image: https://github.com/rpmessner/docket/blob/92a314f31356a6c7d23f7f0172e66adb4d46c007/docket-1ph.11/notice-658-light/disabled-chat-footer-notice.png?raw=true

## Verification and review

- Built with `nice -n 19 env CARGO_BUILD_JOBS=3 /usr/sbin/mise exec -- cargo build -p docket-cli --locked`. `.pi/chat-support-capture.py` captured two native cards for each width and variant on private headless Sway. Only the synthetic Atlas repository, fake `gh`, fake `hc`, and fake `coordinator-start` were available to the window. The launcher log was empty 8 of 8 times. Changing the fixture declaration between the PR and question captures did not change capability. The window showed one notice per unsupported frame and none on Before or Supported.
- `python3 .pi/chat-support-crop.py` produced 16 PNGs and verified four supported cards against their Before crops. ImageMagick reported zero changed pixels for all 16 published blobs against the inspected local crops. An initial comparison passed a file descriptor without an image format and failed to decode; `png:-` corrected the comparison.
- **Standards** (against `29730edb`): the prototype uses the real renderers and disabled control style. Replaced the first draft's executable probe with a cached read of a private fixture declaration, so opening a mockup cannot start the launcher. No open Critical or Important findings in the throwaway diff. The environment switch and render-time fixture read are not production code.
- **Spec:** both choices, both widths and themes, Before and Supported, and one notice per unsupported window are pictured. The supported cards do not change. Step cards share the local chat control but were not part of the picture matrix. The real launcher path, supported chat delivery and existing-chat focus were not exercised; this is a design round.
- **Risk:** the fake declaration models two outcomes only, not an installer contract. The capture checked the no-launch boundary in the real window. The placeholder disabled button omits click and tab handling; if picked, check assistive technology semantics in the product build. Do not merge the prototype.

## Commit and gate

Throwaway HEAD `ab863e943ccbd9a4aed7386180d327deecd3033e`. `cargo fmt --all --check`, `git diff --check` against the brief base, and `docket check` in the ticket checkout passed. Docket reported unrelated existing ticket warnings. The design brief explicitly lists no closeout gate commands; no recorded gate or product test suite ran.

No preview or user window was started. All private Sway and Docket processes exited; checked the recorded PIDs. Build command terminals `t67b` and `t67s` exited 0. No interactive test sessions started.
