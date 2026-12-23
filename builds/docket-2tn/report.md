# docket-2tn: count waiting research reviews

**Recommend Counted.** Keep the existing badges. With one open question and one waiting review, the project badge and Decisions total read **2** instead of **1**. After Accept, both return to **1**. The Questions tab stays at **1**, and the Results badge goes away.

At 658 px, look at the **Decisions** tab above **Questions** and **Results**. At 1198 px in split view, there is no Decisions total on the strip; look at the project badge. At 1198 px with the Decisions pane hidden, look beside **Show decisions** at the upper right.

A waiting review is a question record with `kind: review`. The Questions tally already excludes that kind. The prototype adds the same waiting-review count that powers Results once to each aggregate. Accept changes the record to `Answered`, which removes it from the waiting-review count without removing the ordinary question.

## Evidence

The [design pack](evidence/design-pack.md) explains the count and what stays unchanged. The 16 PNGs came from the native Docket window in isolated headless Sway at 658 × 800 and 1198 × 800. Both palettes use the same made-up Harbour records. I clicked the existing **Accept** control in each palette and checked the scratch store: the review became `Answered` with `decision: accept`, while the ordinary question stayed `Open`. I checked the badge numerals and the receipt in the captures and verified that all 16 pinned GitHub blobs match the local PNGs.

Folder: `~/dev/utils/reviewcount/.pi/design/docket-2tn`. The only option is `Counted`, saved as `counted.png` for all ten groups. The six waiting and focused groups also have `before.png`. The four accepted groups show the result of clicking Accept with Counted enabled.

Image: https://github.com/rpmessner/docket/blob/e0035bae32c412e35d32bc9a9fed80aa71ae8f8f/docket-2tn/waiting-658-dark/before.png?raw=true
Image: https://github.com/rpmessner/docket/blob/e0035bae32c412e35d32bc9a9fed80aa71ae8f8f/docket-2tn/waiting-658-dark/counted.png?raw=true
Image: https://github.com/rpmessner/docket/blob/e0035bae32c412e35d32bc9a9fed80aa71ae8f8f/docket-2tn/waiting-658-light/before.png?raw=true
Image: https://github.com/rpmessner/docket/blob/e0035bae32c412e35d32bc9a9fed80aa71ae8f8f/docket-2tn/waiting-658-light/counted.png?raw=true
Image: https://github.com/rpmessner/docket/blob/e0035bae32c412e35d32bc9a9fed80aa71ae8f8f/docket-2tn/waiting-1198-dark/before.png?raw=true
Image: https://github.com/rpmessner/docket/blob/e0035bae32c412e35d32bc9a9fed80aa71ae8f8f/docket-2tn/waiting-1198-dark/counted.png?raw=true
Image: https://github.com/rpmessner/docket/blob/e0035bae32c412e35d32bc9a9fed80aa71ae8f8f/docket-2tn/waiting-1198-light/before.png?raw=true
Image: https://github.com/rpmessner/docket/blob/e0035bae32c412e35d32bc9a9fed80aa71ae8f8f/docket-2tn/waiting-1198-light/counted.png?raw=true
Image: https://github.com/rpmessner/docket/blob/e0035bae32c412e35d32bc9a9fed80aa71ae8f8f/docket-2tn/focused-1198-dark/before.png?raw=true
Image: https://github.com/rpmessner/docket/blob/e0035bae32c412e35d32bc9a9fed80aa71ae8f8f/docket-2tn/focused-1198-dark/counted.png?raw=true
Image: https://github.com/rpmessner/docket/blob/e0035bae32c412e35d32bc9a9fed80aa71ae8f8f/docket-2tn/focused-1198-light/before.png?raw=true
Image: https://github.com/rpmessner/docket/blob/e0035bae32c412e35d32bc9a9fed80aa71ae8f8f/docket-2tn/focused-1198-light/counted.png?raw=true
Image: https://github.com/rpmessner/docket/blob/e0035bae32c412e35d32bc9a9fed80aa71ae8f8f/docket-2tn/accepted-658-dark/counted.png?raw=true
Image: https://github.com/rpmessner/docket/blob/e0035bae32c412e35d32bc9a9fed80aa71ae8f8f/docket-2tn/accepted-658-light/counted.png?raw=true
Image: https://github.com/rpmessner/docket/blob/e0035bae32c412e35d32bc9a9fed80aa71ae8f8f/docket-2tn/accepted-1198-dark/counted.png?raw=true
Image: https://github.com/rpmessner/docket/blob/e0035bae32c412e35d32bc9a9fed80aa71ae8f8f/docket-2tn/accepted-1198-light/counted.png?raw=true

## UX critique

The existing pill style keeps the additional count legible without taking attention from the note or adding another category to the project badge. Badge spacing, alignment, type, and color stayed consistent across sizes and palettes. The Accept receipt and lower counts make the state change visible without new copy. No brand lens applies; this repo has no brand reference file.

**Open, severity 2:** With a review as the only waiting item, the newly visible project badge opens **Work approvals**, not **Results**. I reproduced this in a separate scratch repo: `ui state` reported `decisions: Go` and zeros for Questions and Work approvals after I clicked the badge. The pictures do not change where the badge goes. In the implementation design, ask whether the badge should open **Results** when a review is the only waiting type. Keep the current priority for other waiting types unless the owner asks to change it.

## Review notes

- **Standards:** No open findings. The throwaway code reuses the Results predicate and keeps the prototype count behind `DOCKET_MOCKUP_REVIEW_COUNT`. No new state machine, storage, or dependencies.
- **Spec:** The approved scope for this round is count-only pictures. Both totals and the existing Results receipt are pictured where present. The badge destination finding is separate from the count change. Multi-project and remote layouts were not captured.
- **Risk:** No persistence, wire format, public API, shared config, or concurrency changes. Accept wrote only to the scratch store through the existing review action. Do not merge the design branch.

## Commit and checks

Prototype commit `3a54fdca43ae86a73ca66cabbe8063df2dbf5c4e` on `design/docket-2tn-review-count`, reviewed against `793ad20291e89ba9098e58b966c2a83f140f1ef5`. Worktree clean. No product build was published; the coordinator published images only.

No full gate is required for this mockup round. At `3a54fdca`, `nice -n 19 env CARGO_BUILD_JOBS=4 /usr/sbin/mise exec -- cargo build --locked -p docket-cli` passed in 4.81 s, `/usr/sbin/mise exec -- cargo fmt --all --check` passed, and `git diff 793ad20291e89ba9098e58b966c2a83f140f1ef5...HEAD --check` passed. Offline `docket check` in the main checkout returned `valid: true` with no errors and unrelated ticket warnings.

Capture and check terminals: `t392`, `t395`, `t396`, `t39f`, `t39h`, `t39j`, `t39n`. All stopped or exited. I confirmed no Docket window remained in the scratch Sway before stopping it. No preview or Try it for a mockups-only round.
