# docket-7vd — All projects, Decisions

**Recommendation: Choose a project.** The missing tab becomes visible, and one click on docket opens its existing Work approvals, including Approved → Move to Backlog. Combined saves that click and keeps the ticket pane in All, but requires checkout-aware writes throughout the decision pane. Neither proposal changes owner permissions or single-project screens.

## Today

References at `3b661f4a68712a1a4203917d413e2d1c026f909b`, relative to `crates/docket-window/src/`:

- `view/panes.rs:164–217` (`decision_items`) lists Questions, Your steps, Pull requests, Work approvals and Answered for an ordinary project, only pulls for a watched project, and only questions and pulls for All. `desk.rs:329–346` (`route_scope`) leaves All on ShowGo or ShowSteps, even untargeted. Untargeted questions and pulls stay in All. Adding tab labels alone would silently switch scope.
- **Not all counts include the missing work.** Decisions / Show decisions in All sum only questions and pulls (`view/panes.rs:95–103`, `scope.rs:274–297`). The picker’s All row also sums just those two across active projects (`view/picker.rs:291–296`). The queue helper excludes parked questions but does not apply that filter to pulls.
- **Local and named project counts do include it.** `machines/view.rs:101–116,137–148` totals active projects’ questions, open steps, actionable pulls and pending approvals, with `?` or `N+` for incomplete reads. `view.rs:171–197,255–264`, `view/picker.rs:234–256,297–309`, `view/picker/shortcuts.rs:36` use all four for local projects, pulls only for watch-only, no badge for parked. Clicking a project number already switches to that project, prioritizing pulls, questions, steps, then approvals. `steps.rs:243–248` counts open steps; `go.rs:143–152` counts New and waiting unmarked work, not Approved. The top-level total is not a count of approved tickets.
- `questions/cards.rs:277–318` shows project name · status, keyed by checkout and question ID. `pulls/view.rs:190–236` shows Local · project name · GitHub · #number · status, keyed by checkout and URL. Both sort oldest first. Neither requires switching the ticket pane.

## Proposed views and counts

Both retain five tabs. Use the same accessible pending queues for Decisions, Show decisions and the All picker total: waiting questions + open steps + actionable pulls + New and legacy unmarked approvals. Keep Local and individual project badges, their current destinations and watch/parking rules. Preserve partial-read indicators and cap totals after summing. Do not include Answered, receipts, finished epics or Approved. Keep Approved-only projects reachable even without an orange badge. A click on a named project’s number still opens that project’s priority queue. An All total must reveal Decisions with an available queue, not silently fall back to a previous project.

Fixture: docket 5 steps, 2 ready, 9 approved; waveform 1 step, 1 ready, 1 approved; zinnia none. Thus 7 + 2 = 9 pending; 6 steps + 3 approvals = 9. Answered (4) is history only. The isolated renderer has no live machine feed (Local `?`, Herdr offline); the project and pane counts are fixture data. At 1198 the movable divider is at 48%, with the existing empty Backlog message on the left. At 658 Decisions fills the window.

### Combined

Group each new list by project in picker order, with initial, name and count. Act in place. Keep Approve all ready above only that project’s ready rows and Approved under each group. The pictures show docket collapsed and waveform expanded to expose Move to Backlog. Answered uses the same grouping, opening the existing history by checkout and question ID; no distinct layout. No cross-project batch.

### Choose a project

Opening each of the three tabs shows a one-line instruction and a button per nonempty project. Buttons name the project and item counts. Choosing one switches the whole window to that checkout **and the requested tab**, not the last remembered tab or badge priority. Answered uses “Choose a project to see answered questions.” Keep questions and pulls combined. This adds one click before the existing controls.

### Cost and safeguards

`go/view.rs:539–544,606–650` builds a batch from IDs and displays feedback. `go.rs:110,154–227,235–296` uses a single receipt and selected repo for writes, Undo and notices. Combined needs checkout-bound actions, ready snapshots, disclosure state, errors, receipts, Undo and delivery. Revalidate each batch independently; never reuse the active picker repo or combine locks. `crates/docket-core/src/repository/write/batch.rs:58–65,106–125,168–170` binds Undo to root and checks for changes. `repository/store.rs:66–77` takes the checkout write lock and common-directory lock. Reuse these per checkout. A stale group should fail locally, not retry elsewhere. Test duplicate IDs across checkouts, stale ready sets, changes during Undo, and independent results. Steps likewise need checkout-bound drafts and delivery. Choose avoids changing these write paths.

## Evidence

Folder: `~/dev/utils/docket-allproj-round/.pi/design/docket-7vd/`. `today-658.png` and `today-1198.png` are local references only. Both options cover the same four changes, in this order. Each PNG is one full GPUI window, 820 px tall.

### Combined — combined.png

steps-658
Image: https://github.com/rpmessner/docket/blob/453abe258fe86624d9fd18e41d321baeeaf7bdf3/docket-7vd/steps-658/combined.png?raw=true
steps-1198
Image: https://github.com/rpmessner/docket/blob/453abe258fe86624d9fd18e41d321baeeaf7bdf3/docket-7vd/steps-1198/combined.png?raw=true
approvals-658
Image: https://github.com/rpmessner/docket/blob/453abe258fe86624d9fd18e41d321baeeaf7bdf3/docket-7vd/approvals-658/combined.png?raw=true
approvals-1198
Image: https://github.com/rpmessner/docket/blob/453abe258fe86624d9fd18e41d321baeeaf7bdf3/docket-7vd/approvals-1198/combined.png?raw=true

### Choose a project — choose.png

steps-658
Image: https://github.com/rpmessner/docket/blob/453abe258fe86624d9fd18e41d321baeeaf7bdf3/docket-7vd/steps-658/choose.png?raw=true
steps-1198
Image: https://github.com/rpmessner/docket/blob/453abe258fe86624d9fd18e41d321baeeaf7bdf3/docket-7vd/steps-1198/choose.png?raw=true
approvals-658
Image: https://github.com/rpmessner/docket/blob/453abe258fe86624d9fd18e41d321baeeaf7bdf3/docket-7vd/approvals-658/choose.png?raw=true
approvals-1198
Image: https://github.com/rpmessner/docket/blob/453abe258fe86624d9fd18e41d321baeeaf7bdf3/docket-7vd/approvals-1198/choose.png?raw=true

## Design review

Data: skipped, no table or column changes. State and flows: static view alternatives only, no implemented transitions or new state machine. Proposed route: All → tab → group action in All, or All → tab → project button → same project tab. On missing checkout stay in All and explain “This project is no longer available. Choose another project.” Empty: “No open steps”, “No work approvals or approved tickets”, “No answered questions”. Partial: retain readable groups and name the unavailable project. Loading: retain the current snapshot during refresh; no new fetch on tab selection. Success: update the affected counts and preserve existing receipts and Undo.

- Major (3), hierarchy, composition and recognition: the default wide split hid tabs behind chevrons. Used the existing divider to show all five without changing the product. Production should verify discovery at smaller split widths. The law of common region informed one surface per project, keeping batch scope visible.
- Minor (2), colour and affordance: secondary outlines were 1.40:1 against button fill. Theme muted outlines give 5.05:1, foreground 8.83:1. Actions remain labelled at rest.
- Minor (1), density and typography: shortened chooser copy to one line and aligned the approved ticket ID with the other muted IDs. No remaining clipping, overlap or broken glyphs in full-size review. No further visual issues. Brand lens skipped: no mood, voice or tokens document. Hover, keyboard and failure interactions are not demonstrated by mockups.

## Standards

Throwaway commit `dc21e78b34627190f5066694ef8db2a91cfdc342` only. Test-only `view/round.rs`, `input_tests/round.rs` and shell, shot, picker and pane hooks. Replaced interior mutability, direct file writes and an ignored test after initial gate failures. No suppressions, protected edits or open findings. Clean diff check against the brief base.

## Spec

Eight option pictures and two separate references. All ten unique, inspected at native size. No open mockup findings. No third option: neither a bare hint nor silently switching to the last project solves discovery as well. No live action handlers, product change or Try it by design.

## Risk

No persistence, wire, public API, shared configuration or concurrency changes. Test-only fixture state travels with the snapshot. No live window, owner record or child terminal used. The proposed combined write paths remain unimplemented and unverified.

## Verification and next step

`DOCKET_ROUND_7VD=1 cargo test -p docket-window --locked --lib capture_7vd`: 1 passed, including byte comparison of all ten re-renders. All eight local option blobs matched their paths at coordinator pin `453abe258fe86624d9fd18e41d321baeeaf7bdf3` via `git hash-object` and `git rev-parse`.

Final `CARGO_BUILD_JOBS=3 RUST_TEST_THREADS=3 nice -n 19 scripts/gate.sh`: fmt, Clippy and workspace tests passed (window 439 passed, 0 failed, 0 ignored); advisories ok, bans ok, licenses ok, sources ok; lint floor ok (68 entries, 6 crates); boundary OK; text guard ok (789 tests, 0 expectations); Python 10 tests OK. Main checkout `docket check`: valid, no errors; unrelated claimed/nothing-running warnings for docket-4bo.13 and docket-ho9.

Ready for the pictured choice. Retire this prototype; build the selected option from the base. No push, PR, merge or ticket close.
