# docket-4kb.8 · Design round only

**The reader hides Move to Backlog under Approval.** In 13 reachable opens, zero readers showed it directly and all 13 offered it in the menu. The owner was looking in the reader. The coordinator reports that today's owner screenshot shows the existing Work approvals button beside grey Remove Go. Those are different controls: inherited work can be parked but has no direct Go to remove. No evidence here of a permissions failure or an installed-version mismatch.

I recommend **button**. It fixes the reader from every route without making each Board card 32 px taller. Choose **row-action** to park from the Board without first opening the reader. Both leave Work approvals alone.

## Diagnosis

Tested at e8a700d4 in the real GPUI headless window. Read-only ticket-file snapshot copied into a temporary test repository, isolated XDG directories, no live builds. Per coordinator clarification, used approved_work.rs-style test fixtures for Go and hold, not CLI owner verbs. Opened cards, titles and step links with pointer events; checked targets before and after clicking Approval. The second and third steps were added as test links. zzz was an open unmarked Decision::Undecided fixture, not a deferred new ticket awaiting review.

| Open from | docket-fn8 · own Go, waiting on owner | docket-4kb.2 · inherited from docket-4kb | docket-zzz · undecided |
|---|---|---|---|
| Board → epic tile or No epic → card | Menu only | Menu only | Menu only |
| List → row | Menu only | Menu only | Menu only |
| Graph → Epic map | Absent: standalone | Menu only | Absent: standalone |
| Your steps → ticket link | Menu only | Menu only | Menu only |
| Work approvals → title | Visible on row; reader menu only | Visible on row; reader menu only | Visible on row; reader menu only |
| Backlog tab | Absent: active | Absent: active | Absent: active |

Board, List, Graph nodes and step cards lacked a visible move control. Work approvals already had it for all three. Timeline shows it for open tickets on hover, selection or focus (docket-window/src/timeline/triage.rs:307–323). Two navigation findings, not fixes: Graph builds nodes only from epic children (docket-core/src/graph.rs:195–218); Backlog excludes active work and lists only decided parked tickets (docket-core/src/backlog.rs:79–94). Deferred tickets awaiting a decision are distinct (repository/write/decision.rs:51–73).

Reader rules at base: docket-window/src/drawer.rs:239–240 excludes closed tickets and documents; go/reader.rs:28–36,68–85,143–148 offers no second move for parked work and locks changes for unknown or live builds. go/approved.rs:244–281 and go/view.rs:569,742 supply row controls. In docket-core/src, repository/write.rs:113 rejects agent parking of approved work. repository/write/withdrawal.rs:31–35,45–72,86–93,110 checks owner, current ticket/approval and affected builds; explicit parking accepts inherited Go. repository/write/triage.rs:152–158,250–270 covers owner triage, closed and already parked work. No move submitted.

## Design pack · UI

Folder: ~/dev/utils/docket-parkaction/.pi/design/docket-4kb.8/ (diagnosis.md and three change folders). Six synthetic whole-window PNGs, plus three local today comparisons excluded from publication. The coordinator pinned the six images on pr-assets at 6857eaa540ccc066f941338e896acd43cc2181ce. All six rerendered byte-identically to the pinned blobs.

### button

reader-658 — direct approval, long title, compact Move to Backlog beside Approval.
Image: https://github.com/rpmessner/docket/blob/6857eaa540ccc066f941338e896acd43cc2181ce/docket-4kb.8/reader-658/button-658.png?raw=true

reader-1198 — same control in the split reader.
Image: https://github.com/rpmessner/docket/blob/6857eaa540ccc066f941338e896acd43cc2181ce/docket-4kb.8/reader-1198/button-1198.png?raw=true

row-658 — Board unchanged; open a card to move it.
Image: https://github.com/rpmessner/docket/blob/6857eaa540ccc066f941338e896acd43cc2181ce/docket-4kb.8/row-658/button-658.png?raw=true

### row-action

reader-658 — same control, inherited approval.
Image: https://github.com/rpmessner/docket/blob/6857eaa540ccc066f941338e896acd43cc2181ce/docket-4kb.8/reader-658/row-action-658.png?raw=true

reader-1198 — actions wrap together below the long approval label; Board visible alongside.
Image: https://github.com/rpmessner/docket/blob/6857eaa540ccc066f941338e896acd43cc2181ce/docket-4kb.8/reader-1198/row-action-1198.png?raw=true

row-658 — direct action on each eligible Board card.
Image: https://github.com/rpmessner/docket/blob/6857eaa540ccc066f941338e896acd43cc2181ce/docket-4kb.8/row-658/row-action-658.png?raw=true

## Visual checks

Inspected all nine images at 1×. Six epics, 30 tasks, 91-character epic in the dataset (one beyond the 90-character target), 160-character title and docket-dnc.37.17. Board shows one selected epic. No overlapping controls or mid-glyph cuts in final pictures. GPUI measured 108×26 px inner Move bounds, 10 px to Approval: x=341→449 vs 459 at 658, 881→989 vs 999 in split, 797→905 vs 915 after wrapping. First ready card at 658: x=338–642, y=228.5–311; button x=525–633, y=278–304. Card height 50.5→82.5 px. Nine distinct hashes.

Affordance and hierarchy: fixed the hidden action by showing its words. Composition: Law of Proximity keeps both controls together with an 8 px visual gap. Density: Board repetition costs space; prefer button. Typography: recaptured the narrow inherited reader at 882 px height to avoid a partial heading. A long epic name cut mid-glyph in the existing Board header and a long split-reader title stopped after three lines; used a shorter selected epic and split title for final shots, not product fixes. Colour: Work approvals compact control uses theme text on fill (8.83:1); existing outline is subtle (1.61:1 against surface), retained for parity. No new icons. No brand document applied.

Data: skipped, no schema change. State: skipped, no new state or event. Flows: skipped, both unchanged. No new empty/loading/partial/success/error copy or behaviour. Mockups only, not wired actions.

## Standards

Compared e8a700d4fa678c1c11b7b86f750b441e4fdb7342...59ef07e8cadfef88e9b54083877814c11e9caf69. Fixed fixture writer, arithmetic and function-length lint findings. Four window files only; no protected changes. No open critical or important findings.

## Spec

Ready for owner choice. Two pictured options, three changes each. Existing direct Work approvals action retained by agreement. Five impossible route combinations documented rather than simulated. No product implementation or installed-window verification in this round.

## Risk

Test-only displays, disposable fixtures; no production persistence, API, wire, concurrency or shared config changes. No open critical or important findings. Real build must wire the selected action to existing owner guards, verify clicks and check that card action clicks do not also open the reader. Retire throwaway commit 59ef07e8cadfef88e9b54083877814c11e9caf69; do not merge it.

## Verification

Focused park_probe and park_pictures passed with fixtures enabled. CARGO_BUILD_JOBS=2 RUST_TEST_THREADS=2 nice -n 19 scripts/gate.sh exited 0. Window: 463 passed, 0 failed. Cargo deny: advisories ok, bans ok, licenses ok, sources ok. Lint floor ok (68 entries, 6 crates). Text guard ok (813 tests, 0 expectations). Python: Ran 10 tests, OK. Full output in .pi/design/gate.log. Main docket check valid, no errors; unrelated claimed/nothing-running warnings. No child terminals or desktop windows started. No Try it for this design-only round.
