# docket-xg4.44 — Stalled design round

**Recommendation: C, Coordinator handoff shelf.** Board and List use Stalled for tickets that need intervention, and the footer counts those same tickets. The shelf makes normal handoffs visible without inflating either **Building** or **Stalled**.

Design pack: `~/dev/utils/docket/builds/docket-xg4.44/evidence/design-pack.md`. The coordinator published the pictures at `7abea7cfb382d2e3fc6aa83f3ea3eb04b2f9cf95` and filed `docket-q-85f4b9d161b0237b`. No product change, PR or Try it.

## Options

| Option | Rule on the fixture | Footer |
|---|---|---|
| Before | Six ordinary handoffs and four escaped builds all show as Stalled on Board; the List also misclassifies the unreadable hold, so it has 11 matches. | **10 stalled** |
| C. Coordinator handoff shelf | Count only the four escaped builds; leave the two live builds in Building and put six waiting builds on a separate Coordinator handoff shelf. | **4 stalled** |
| A. Review / publish lane | Count only the four escaped builds; leave the two live builds in Building and put six waiting builds in a dedicated Review / publish lane. | **4 stalled** |
| B. Mark within Building | Count only the four escaped builds and leave the six waiting builds in Building with a neutral document mark and waiting text next to the two live builds. | **4 stalled** |

All three use “Waiting for review” for four handoffs and “Waiting to publish” for the other two. An unreadable hold or question takes Blocked precedence on Board and List with the matching warning. It does not contribute to Stalled. The fixture has a real scratch unreadable hold, `harbor-13`; the two supplemental Blocked List crops in the pack show it. The rule takes the same branch for an unreadable question, which was not separately pictured.

## Picture review

- **C:** Best split of visual weight. Stalled stays near the top and the common region below gives the six handoffs a visible home without another narrow lane. Open minor: a tall Board can push the shelf below the fold. Check a crowded Board before committing to the shelf's placement.
- **A:** Fastest to scan for review work, but gives it the same lane weight as active problems and makes one Stalled title wrap at 658. Keep a useful minimum lane width if adding the fourth lane. Changed the title from “Review queue” to “Review / publish” so the heading covers both card labels.
- **B:** Preserves column rhythm, but “Building (8)” next to “2 running” asks the reader to reconcile two counts. Added the neutral document mark and text to the six waiting cards. If picked, expose “2 running · 6 waiting” in the heading rather than hiding the distinction in the cards.
- **Shared:** Stalled filter selection and short per-ticket reasons are legible without color. Native typography and card affordances are unchanged. The inherited light chip was marginal at 4.46:1; dark measured 4.86:1. Leave light chip ink to the footer styling round. No keyboard or color-vision simulation check. Brand lens not applicable.

## Evidence and checks

- Prototype sources: `crates/docket-window/src/board/stalled_prototype.rs`, plus narrowly gated Board, List and footer edits and the two native capture scripts in `crates/docket-window/prototypes/`. Throwaway commit `3caf67c02c5a848d7eca0bcba8bc59a600c56777`; current-window pin `87e8c8a9` came in through `80843e3a`. Worktree clean. Nothing pushed from the build.
- `CARGO_BUILD_JOBS=4 nice -n 19 /usr/sbin/mise exec -- cargo build -p docket-cli --locked` exited 0, and the capture ran from that binary. `nice -n 19 python3 crates/docket-window/prototypes/capture_stalled.py` used private headless Sway and scratch XDG directories, a made-up repo and stub Herdr replies. Captures used the native Board and List in the ticket-only view, then cropped and inset the native chip from each frame. No owner's window used; capture processes exited and the final private PIDs were absent from `ps`.
- `nice -n 19 python3 crates/docket-window/prototypes/compose_stalled.py` exited 0. It checked visible Stalled membership and the chip value at both widths, and the two extra Blocked List crops. Before: Board `01`–`10`, List `01`–`10` plus `13`, chip 10. In all afters: Board/List `01`–`04`, chip 4. Supplemental Blocked List: only `13`, chip still 4. Manually inspected the lane, marked cards, shelf, filter and crops.
- `git diff --check 4b438090dfa7922a3cd327c71baa33ab37d7cbaa...HEAD` and `/usr/sbin/mise exec -- cargo fmt --all --check` passed. Main-checkout `docket check` returned `valid: true` and no errors, with existing uncommitted-ticket warnings. No closeout gate command or full tests: the brief explicitly exempts this throwaway design branch and lists no gate entries.

## Review notes

- **Standards:** Reviewed the diff against `4b438090dfa7922a3cd327c71baa33ab37d7cbaa`, separating the prescribed incoming merge from `80843e3a...HEAD`, the owned slice. No Critical/Important findings. Minor: A and C borrow the unused capacity cell and the capture uses fixture IDs to stand for real observations; neither is a production seam. No added dependency, lint relaxation, or lifecycle transition.
- **Spec:** Fixed Important issues found in the first native capture: the epic overview hid the lanes; the wrong scratch hold path made the unreadable claim count; and the baseline narrow capture clipped the last two cards. Final renders show each option at both widths and preserve the baseline 10-versus-11 mismatch. No remaining Critical/Important findings for the design round. Deliberately not built: evidence detection from real Herdr and closeout, unfiltered handoff rows/new filters, and the footer click behavior. Confirming which existing signal proves that an ended turn is truly queued is work for the selected build; don't infer it from `done` alone.
- **Risk:** No persistence, wire, public API, shared config, or concurrency change in the owned diff. The local prototype is env-gated and only intended for the made-up fixture; no product integration or broad regression claim.

## Published images

Question order: C (shared before and after, by change), A, B. Montages follow and are not part of the 16-image question.

Image: https://github.com/rpmessner/docket/blob/7abea7cfb382d2e3fc6aa83f3ea3eb04b2f9cf95/docket-xg4.44/board-1198-dark/before.png?raw=true
Image: https://github.com/rpmessner/docket/blob/7abea7cfb382d2e3fc6aa83f3ea3eb04b2f9cf95/docket-xg4.44/board-1198-dark/handoff-shelf.png?raw=true
Image: https://github.com/rpmessner/docket/blob/7abea7cfb382d2e3fc6aa83f3ea3eb04b2f9cf95/docket-xg4.44/list-1198-dark/before.png?raw=true
Image: https://github.com/rpmessner/docket/blob/7abea7cfb382d2e3fc6aa83f3ea3eb04b2f9cf95/docket-xg4.44/list-1198-dark/handoff-shelf.png?raw=true
Image: https://github.com/rpmessner/docket/blob/7abea7cfb382d2e3fc6aa83f3ea3eb04b2f9cf95/docket-xg4.44/board-658-light/before.png?raw=true
Image: https://github.com/rpmessner/docket/blob/7abea7cfb382d2e3fc6aa83f3ea3eb04b2f9cf95/docket-xg4.44/board-658-light/handoff-shelf.png?raw=true
Image: https://github.com/rpmessner/docket/blob/7abea7cfb382d2e3fc6aa83f3ea3eb04b2f9cf95/docket-xg4.44/list-658-light/before.png?raw=true
Image: https://github.com/rpmessner/docket/blob/7abea7cfb382d2e3fc6aa83f3ea3eb04b2f9cf95/docket-xg4.44/list-658-light/handoff-shelf.png?raw=true
Image: https://github.com/rpmessner/docket/blob/7abea7cfb382d2e3fc6aa83f3ea3eb04b2f9cf95/docket-xg4.44/board-1198-dark/review-lane.png?raw=true
Image: https://github.com/rpmessner/docket/blob/7abea7cfb382d2e3fc6aa83f3ea3eb04b2f9cf95/docket-xg4.44/list-1198-dark/review-lane.png?raw=true
Image: https://github.com/rpmessner/docket/blob/7abea7cfb382d2e3fc6aa83f3ea3eb04b2f9cf95/docket-xg4.44/board-658-light/review-lane.png?raw=true
Image: https://github.com/rpmessner/docket/blob/7abea7cfb382d2e3fc6aa83f3ea3eb04b2f9cf95/docket-xg4.44/list-658-light/review-lane.png?raw=true
Image: https://github.com/rpmessner/docket/blob/7abea7cfb382d2e3fc6aa83f3ea3eb04b2f9cf95/docket-xg4.44/board-1198-dark/building-mark.png?raw=true
Image: https://github.com/rpmessner/docket/blob/7abea7cfb382d2e3fc6aa83f3ea3eb04b2f9cf95/docket-xg4.44/list-1198-dark/building-mark.png?raw=true
Image: https://github.com/rpmessner/docket/blob/7abea7cfb382d2e3fc6aa83f3ea3eb04b2f9cf95/docket-xg4.44/board-658-light/building-mark.png?raw=true
Image: https://github.com/rpmessner/docket/blob/7abea7cfb382d2e3fc6aa83f3ea3eb04b2f9cf95/docket-xg4.44/list-658-light/building-mark.png?raw=true

Image: https://github.com/rpmessner/docket/blob/7abea7cfb382d2e3fc6aa83f3ea3eb04b2f9cf95/docket-xg4.44/montage/handoff-shelf.png?raw=true
Image: https://github.com/rpmessner/docket/blob/7abea7cfb382d2e3fc6aa83f3ea3eb04b2f9cf95/docket-xg4.44/montage/review-lane.png?raw=true
Image: https://github.com/rpmessner/docket/blob/7abea7cfb382d2e3fc6aa83f3ea3eb04b2f9cf95/docket-xg4.44/montage/building-mark.png?raw=true
