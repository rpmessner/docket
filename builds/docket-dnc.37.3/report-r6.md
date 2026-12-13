# docket-dnc.37.3 round 6 — coordinator routing merge review

`1e02edea687d783aa53077a4b7b552ff982fb775` on top of `eaaaba48813e043457d801e04e7711fdd2f7a2cf`. Hook passed, worktree clean, no push.

**The conflict resolution in `deliver_using` was correct.** `job.root` selects the route and journal checkout before dispatch. The completion updates that same checkout’s notice by ID and revision, even if the owner switched away. The sender still receives the original asker and fallback route. The bug was on the read side: `failed_answers(root)` looked up another repo’s question in the selected inbox. It hid failures when the owner switched away and could misattribute them when IDs and revisions matched.

- `question_view(root)` now supplies the active or parked inbox for failure counts and waiting receipts. `question_view_mut` handles delivery results and receipt timers. `ui shot` temporarily takes and restores the parked views so inactive repo marks also appear in captures.
- The repo button keeps its name as its click target. An inline `!` sits before the two counts. The selected checkout’s warning occupies the left side of the footer; Builds stays on the right. At 658 px the sentence wraps to two lines without covering the content or button. At 1198 and wide it fits on one line. No floating notices.
- `catch_up_once` and `replaced_coordinator` now click `test-1.1` and `Mark go` rather than flat-layout coordinates. Both failed on the merge and pass now. New `failed_answer_warns_only_on_its_checkout_after_switching_mid_delivery` failed with zero undelivered repos instead of one. It switches before the result, uses identical IDs and revisions, and checks the count, warning, badge location, status-line bounds and absence of the warning sentence on the healthy repo.

## Evidence

In a scratch window with no reachable Herdr, I answered a Harbor fixture question and immediately selected Atlas. `ui state` reported only Harbor under `undelivered_answers` (1) and `coordinator_warnings`. Switching back showed the sentence again. The captures show Harbor’s mark beside its question and pull counts, even with Atlas selected.

| Size | Harbor active | Atlas active |
| --- | --- | --- |
| 658 × 689 | [Questions](evidence/r6-narrow-settled.png) | [Inactive mark](evidence/r6-narrow-inactive.png) |
| 1198 × 689 | [Pull requests](evidence/r6-owner-settled.png) | [Inactive mark](evidence/r6-inactive.png) |
| 2536 × 1392 | [List](evidence/r6-wide.png) | [Inactive mark](evidence/r6-inactive-wide.png) |

Scratch PID 3670242 on silent workspace 15 closed. Final Hyprland check found only PID 3672104 with `/run/user/1000`, untouched. No real owner actions or coordinator delivery.

`cargo test -p docket-window --locked`: 151 passed. `scripts/gate.sh` exit 0 (`target/r6-gate`), no warnings. `docket check` valid and `git diff --check eaaaba4..HEAD` clean.

```text
advisories ok, bans ok, licenses ok, sources ok
lint floor ok (68 entries, 6 crates)
test tests::platform_names_stay_in_platform ... ok
text guard ok (277 tests, 0 expectations)
Ran 10 tests in 0.283s
OK
```
