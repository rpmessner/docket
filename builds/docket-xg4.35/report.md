# Pull request card spacing

**Recommend Fitted.** Keep the 12 px padding and let each card end after its own content. Equal heights would put blank space back under shorter cards. Copy number moves into the right side of the header and still appears on hover or focus. Both 658 px hover pictures show it without covering the PR title or number.

## Cause

At `793ad202`, `number::reveal` adds Copy number as a regular layout child. Opacity hides it until hover or focus, but the row still takes up space. In the per-repo `listed_pull`, the child comes after the actions and note. The 8 px flex gap and the hidden control add 29 px. The 658 px light capture of #17 has 44 px of clear space below the note before and 15 px with Fitted, close to the 13 px above the header's first visible ink. The card has no minimum height. The 18 px action-note line box contains the actual note and does not cause the extra band.

At this base, the separate `combined_pull_card` in All projects has no inline actions. Its hidden Copy number child comes before the header, so Fitted removes 21 px of blank space **above** the content there. If the owner picks docket-xg4.25's shared action card for All projects, use the same header overlay there, too. This prototype does not import that unmerged design.

## Pictures

One option, **Fitted**. The following order maps the change folders to the before and Fitted files. Local folder: `~/dev/utils/prcardband/.pi/design/docket-xg4.35`.

**Per-repo, 1198 dark.** Before, then Fitted. #17 is waiting, #15 is sent back, and #12 has no action row or action note.

Image: https://github.com/rpmessner/docket/blob/2e8b4f5b1c702dcdb916b7c4c256a8fa38816dec/docket-xg4.35/per-repo-1198-dark/before.png?raw=true
Image: https://github.com/rpmessner/docket/blob/2e8b4f5b1c702dcdb916b7c4c256a8fa38816dec/docket-xg4.35/per-repo-1198-dark/fitted.png?raw=true

**Per-repo, 1198 light.** Fitted.

Image: https://github.com/rpmessner/docket/blob/2e8b4f5b1c702dcdb916b7c4c256a8fa38816dec/docket-xg4.35/per-repo-1198-light/fitted.png?raw=true

**Per-repo, 658 dark.** Before, then Fitted.

Image: https://github.com/rpmessner/docket/blob/2e8b4f5b1c702dcdb916b7c4c256a8fa38816dec/docket-xg4.35/per-repo-658-dark/before.png?raw=true
Image: https://github.com/rpmessner/docket/blob/2e8b4f5b1c702dcdb916b7c4c256a8fa38816dec/docket-xg4.35/per-repo-658-dark/fitted.png?raw=true

**Per-repo, 658 light.** Before, then Fitted.

Image: https://github.com/rpmessner/docket/blob/2e8b4f5b1c702dcdb916b7c4c256a8fa38816dec/docket-xg4.35/per-repo-658-light/before.png?raw=true
Image: https://github.com/rpmessner/docket/blob/2e8b4f5b1c702dcdb916b7c4c256a8fa38816dec/docket-xg4.35/per-repo-658-light/fitted.png?raw=true

**Per-repo, 658 light with hover.** Copy number for #17 appears to the right of the project label.

Image: https://github.com/rpmessner/docket/blob/2e8b4f5b1c702dcdb916b7c4c256a8fa38816dec/docket-xg4.35/per-repo-658-light-hover/fitted.png?raw=true

**All projects, 1198 dark.** Before, then Fitted. Waiting and sent-back cards use the compact list renderer at the pinned base.

Image: https://github.com/rpmessner/docket/blob/2e8b4f5b1c702dcdb916b7c4c256a8fa38816dec/docket-xg4.35/all-projects-1198-dark/before.png?raw=true
Image: https://github.com/rpmessner/docket/blob/2e8b4f5b1c702dcdb916b7c4c256a8fa38816dec/docket-xg4.35/all-projects-1198-dark/fitted.png?raw=true

**All projects, 1198 light.** Before, then Fitted.

Image: https://github.com/rpmessner/docket/blob/2e8b4f5b1c702dcdb916b7c4c256a8fa38816dec/docket-xg4.35/all-projects-1198-light/before.png?raw=true
Image: https://github.com/rpmessner/docket/blob/2e8b4f5b1c702dcdb916b7c4c256a8fa38816dec/docket-xg4.35/all-projects-1198-light/fitted.png?raw=true

**All projects, 658 dark.** Fitted.

Image: https://github.com/rpmessner/docket/blob/2e8b4f5b1c702dcdb916b7c4c256a8fa38816dec/docket-xg4.35/all-projects-658-dark/fitted.png?raw=true

**All projects, 658 light.** Before, then Fitted.

Image: https://github.com/rpmessner/docket/blob/2e8b4f5b1c702dcdb916b7c4c256a8fa38816dec/docket-xg4.35/all-projects-658-light/before.png?raw=true
Image: https://github.com/rpmessner/docket/blob/2e8b4f5b1c702dcdb916b7c4c256a8fa38816dec/docket-xg4.35/all-projects-658-light/fitted.png?raw=true

**All projects, 658 dark with hover.** Copy number for #17 appears before **Ready** without covering `#17` or the title.

Image: https://github.com/rpmessner/docket/blob/2e8b4f5b1c702dcdb916b7c4c256a8fa38816dec/docket-xg4.35/all-projects-658-dark-hover/fitted.png?raw=true

## UX critique

Removing the empty row puts the note back next to its action group without changing the gap between cards. Approve is still the most prominent control on a waiting per-repo card. The sent-back receipt stays visible, and the narrow list fits the other-target card without scrolling. Type, labels, and colors are unchanged. The existing Copy number outline blends into the dark All projects hover fill. The accent label is still visible. Leave that minor contrast issue to a separate control pass. The [design pack](evidence/design-pack.md) records all visual lenses and screen states.

## Review notes

- **Standards:** ready for a pictured pick. No Critical or Important findings. The prototype reuses `Number` and stays in the two list layouts. It adds no state machine or lint exceptions. The capture scripts isolate Git, the forge shim, HOME, XDG, and Wayland. The native pointer helper uses only the scratch compositor.
- **Spec:** ready for a pictured pick. The pictures cover both lists and sizes, both themes, the blocker note, a sent-back receipt, and cards without an action note. No new action or copy. The original symptom reproduces in the base window and the extra row is absent in the Fitted window. Keyboard activation, clipboard delivery, long metadata, and cards with Pictures were not exercised. No approval, send-back, or other mutation was attempted.
- **Risk:** not required. No persistence, wire format, public API, shared config, or concurrency changes.

## Verification and handoff

- Throwaway branch `design/docket-xg4.35-pr-card-band` is clean at `2504d7dc0ef7dbbb23fc231f95a822b9f93fdba2`. Base `793ad20291e89ba9098e58b966c2a83f140f1ef5`.
- At that HEAD, `CARGO_BUILD_JOBS=4 RUST_TEST_THREADS=4 RUSTC_WRAPPER=sccache CARGO_BUILD_WARNINGS=deny nice -n 19 /usr/sbin/mise exec -- cargo build --locked -p docket-cli` exited 0. `/usr/sbin/mise exec -- cargo fmt --all --check`, `git diff --check 793ad20291e89ba9098e58b966c2a83f140f1ef5...HEAD`, and main-checkout `docket check` passed. Docket returned `valid: true` with existing ticket warnings.
- `scripts/prototype-pr-card-band.py` captured 16 native PNGs at 1198×980 or 658×980 using `grim` in private headless sway. Checked the dimensions, inspected the pictures, and matched all 16 local `git hash-object` results to the pinned Git blobs. Scratch processes exited. No child test sessions or preview. Build terminals `t386`, `t38c`, and `t38m` exited.
- **Final gate commands:** none listed for this mockups-only round, so no `closeout.py gate` invocation. The coordinator published only the pictures. The build did not push, open a PR, merge, or install anything. The next step is the pictured design pick and a separate product build if Fitted is chosen.
