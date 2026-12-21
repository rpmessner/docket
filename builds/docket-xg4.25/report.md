# docket-xg4.25 · All projects Pull requests mockups

Two options use the same per-repo card. Both show one Refresh with the oldest read, then the waiting cards across repos (`kiln` #42, 4d; `harbor` #17, 2d), then the sent-back cards grouped by repo. The before image already shows Conflicts and check results, but calls Mergeable “Ready,” puts the younger approval first, and lacks the decision actions and shared Refresh.

**Recommend Inline labels** if a separate chip is required. The chip sits after the branch, and the thin group rules leave more emphasis on the cards. Edge labels puts the chip beside pictures and uses filled group headings, which are easier to spot when scrolling.

## Coordinator findings

1. **The repo is already identified.** `KL Local · kiln` gives both the monogram and the full name. The existing pill itself says `KL`, so it is not literally a chip that says `kiln`. Both pictures add the explicitly specified named chip and therefore repeat the name. My preference is to let the existing header satisfy repo identification and omit the second label if the owner agrees; keep Inline labels’ group headings. That is a spec decision, not a third pictured option.
2. **The empty band is on today’s per-repo card.** I captured harbor’s unmodified per-repo view with the same fixture and decision-pane width. On #17, the “Send back is available only for blockers” note has roughly 45 px of empty card below it there and in the All projects mockups. The prototype did not add it. The reference is local only: `.pi/per-repo-reference.png` in the design worktree. Leave the spacing alone in this ticket if the card must stay unchanged; any tightening should apply to the shared card separately.

## Pictures

Worktree folder: `~/dev/utils/allpulls/.pi/design/docket-xg4.25`.

**Current** — `queue-1198/current.png`, today’s All projects screen.

Image: https://github.com/rpmessner/docket/blob/55578fdc8a52dfc4572a859dcafcd9381b73e1ae/docket-xg4.25/queue-1198/current.png?raw=true

**Edge labels** — `queue-1198/edge-labels.png`, chip at the top edge and filled group headings.

Image: https://github.com/rpmessner/docket/blob/55578fdc8a52dfc4572a859dcafcd9381b73e1ae/docket-xg4.25/queue-1198/edge-labels.png?raw=true

**Inline labels** — `queue-1198/inline-labels.png`, chip after branch and thin group rules.

Image: https://github.com/rpmessner/docket/blob/55578fdc8a52dfc4572a859dcafcd9381b73e1ae/docket-xg4.25/queue-1198/inline-labels.png?raw=true

**Edge labels** — `queue-658/edge-labels.png`, narrow.

Image: https://github.com/rpmessner/docket/blob/55578fdc8a52dfc4572a859dcafcd9381b73e1ae/docket-xg4.25/queue-658/edge-labels.png?raw=true

**Inline labels** — `queue-658/inline-labels.png`, narrow.

Image: https://github.com/rpmessner/docket/blob/55578fdc8a52dfc4572a859dcafcd9381b73e1ae/docket-xg4.25/queue-658/inline-labels.png?raw=true

## UX critique

- **Hierarchy and composition:** waiting decisions stay first, and both repo groups fit at both widths. Filled headings are easier to spot; the Inline dividers are quieter. The inherited footer spacing remains as noted above.
- **Typography and color:** increased chip text to the existing 11.5px metadata size. The neutral repo chip does not compete with the green/red badges, whose status is also written out. Only the captured dark theme was reviewed.
- **Density and affordance:** repo-name repetition is avoidable if the owner accepts the existing header. Refresh, pictures, and decision controls retain their native faces; the repo chip reads as a passive label. Inline chips may wrap with long branch names, which the product build should check. Brand lens skipped: no `mood.md`, `voice.md`, or `tokens.md`.
- Design pack with UI states and copy: `builds/docket-xg4.25/evidence/design-pack.md` in the main checkout.

## Review and verification

- **Standards:** no Critical or Important findings. Removed redundant imports and fixed a capture timing issue: the control snapshot could report both repos before Wayland had presented them. Recaptured and inspected all five files. The prototype is opt-in; the existing per-repo and default All projects routes were captured without the options enabled.
- **Spec:** the pictured controls, status words, order, and layout match the visual brief. Today’s shared check renderer shows failures and advisory issues, not passed checks or all pending checks. The fixture shows a blocking failure and a non-blocking failure; full check-result coverage belongs to the product build. Refresh fan-out, same-repo actions, repo-named approval confirmation, right-click, and the other-target section were not verified by these pictures. No action behavior or merge rules were shipped.
- **Risk:** no record, wire, or shared configuration changes. The native captures ran with temporary HOME, XDG and Wayland sockets, fictional Git repos, and `gh`/Herdr shims. Both compositor and app exited after each capture. No preview or child test session. Build terminals `t35y`, `t363`, and `t368` exited.
- **Checks:** `CARGO_BUILD_JOBS=4 CARGO_BUILD_WARNINGS=deny nice -n 19 /usr/sbin/mise exec -- cargo build --locked -p docket-cli` exited 0. `cargo fmt --all --check`, `git diff --check 793ad20291e89ba9098e58b966c2a83f140f1ef5...HEAD`, and main-checkout `docket check` passed (`valid: true`, existing ticket warnings). Native captures were 1198×1280 or 658×1280; all five local PNGs match the pinned Git blobs. The per-repo reference can be reproduced with `python3 scripts/prototype-all-pulls.py current 1198 .pi/per-repo-reference.png --per-repo-reference`.
- **Final gate:** none listed for this mockups-only round; no `closeout.py gate` commands to record. Throwaway branch is clean at `c97786a81378056e268ef717fb1ef3a68b03233e`. Nothing was pushed or merged by the build worker. The next step is the owner’s pictured pick.
