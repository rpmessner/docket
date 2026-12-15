# docket-jei — Restore colour across Docket’s ticket and decision panes

## Summary

Tickets: docket-jei

Design: docket-jei docket-q-0b673a42ee5435e1 "C: Herdr look" (owner pick; legacy choice question, no proposal hash).

The owner chose C with plain titles and quieter details. Related answers: docket-q-deb0241960eb626a (compose our own GPUI widgets, no new dependency) and docket-q-6b97e96a209218d3 (bundle all assets). Geist and the SVGs ship with source and licence notices. The window uses Omarchy colours, not Herdr’s installed theme, zoom or runtime. No zoom setting was added.

Visual change: docket-jei/board: State-coloured headings, dots, working rings and card stripes; project initials and one attention total per project.

Visual change: docket-jei/work: Plain clickable titles, orange Needs you pills, tinted batch preview, approval marks and coloured waits.

Visual change: docket-jei/pulls: Stripes and status chips distinguish checks, conflicts, sent back and approved; delivery warnings stay separate from approval.

Visual change: docket-jei/question: Question type icon, recommendation chip, attention count and selected-card outline.

Visual change: docket-jei/timeline: Idle rail and legend in orange, commit in accent, status marker in green, and coloured outcomes.

Visual change: docket-jei/diff: Added and removed lines get green and red text and washes, with accented hunk headers.

Visual change: docket-jei/error: Red error icon and text on Work approvals; red errors and orange warnings across notices and readers.

Visual change: docket-jei/light: Light Board uses the same roles with contrast-adjusted inks.

Visual change: docket-jei/list: Compact rows, state marks, muted details and orange owner waits.

Visual change: docket-jei/graph: Shared tabs, filters, project sections, finished batch counts and red batch errors.

Visual change: docket-jei/backlog: Shared primary and secondary buttons, tab styling, project sections and footer warnings.

Visual change: docket-jei/picker: Selected project surface, count chips, chevron, warnings and measured shortcuts.

Visual change: docket-jei/steps: Open and done marks, monospace command chips, delivery and failure colours. Four counted queues fit the default 1198 split.

Visual change: docket-jei/machine: Local and remote icons, selected machine surface, remote approval state and answer feedback colours.

Visual change: docket-jei/design-card: Design metadata, recommendation and choice controls share the window’s pills and buttons. Preview wells, loading and failure colours, inline Retry and a compact slideshow toolbar keep the reply row and Close visible at both widths.

## Evidence

Captured: 8dc1f5a891573b469f60122a7c6f22e3a9124c68 1f047d503091d1ede900d0c193c55a031e78ab98

The [owner comparison](design.html) retains the original before (ea9ef12), now (747a923), and A/B/C variants at both widths. Rechecked 118 local images, PNG data and links. The pairs below compare the integrated base to this build instead. They use the same synthetic GPUI fixtures, palette and logical width per pair. The weather fixture seeds the four pull states and a save failure in scratch copies only; other views use the existing grouped, picker, steps and machine fixtures. Captures are offscreen, not the owner's window. All 42 pairs (84 images) decoded and matched in size. The 14 design-card pairs show open, resting, slideshow, failure, loading, answered and superseded at 658 and 1198. Both sides use the same synthetic station-panel proposal; generated IDs and times vary. Publish the PNGs and replace relative links with their published URLs; these are not proposal links.

| Change | Before | After |
| --- | --- | --- |
| docket-jei/board | ![before 658](evidence/board-658-before.png) | ![after 658](evidence/board-658-after.png) |
| docket-jei/board | ![before 1198](evidence/board-1198-before.png) | ![after 1198](evidence/board-1198-after.png) |
| docket-jei/work | ![before 658](evidence/work-658-before.png) | ![after 658](evidence/work-658-after.png) |
| docket-jei/work | ![before 1198](evidence/work-1198-before.png) | ![after 1198](evidence/work-1198-after.png) |
| docket-jei/pulls | ![before 658](evidence/pulls-658-before.png) | ![after 658](evidence/pulls-658-after.png) |
| docket-jei/pulls | ![before 1198](evidence/pulls-1198-before.png) | ![after 1198](evidence/pulls-1198-after.png) |
| docket-jei/question | ![before 658](evidence/question-658-before.png) | ![after 658](evidence/question-658-after.png) |
| docket-jei/question | ![before 1198](evidence/question-1198-before.png) | ![after 1198](evidence/question-1198-after.png) |
| docket-jei/timeline | ![before 658](evidence/timeline-658-before.png) | ![after 658](evidence/timeline-658-after.png) |
| docket-jei/timeline | ![before 1198](evidence/timeline-1198-before.png) | ![after 1198](evidence/timeline-1198-after.png) |
| docket-jei/diff | ![before 658](evidence/diff-658-before.png) | ![after 658](evidence/diff-658-after.png) |
| docket-jei/diff | ![before 1198](evidence/diff-1198-before.png) | ![after 1198](evidence/diff-1198-after.png) |
| docket-jei/error | ![before 658](evidence/error-658-before.png) | ![after 658](evidence/error-658-after.png) |
| docket-jei/error | ![before 1198](evidence/error-1198-before.png) | ![after 1198](evidence/error-1198-after.png) |
| docket-jei/light | ![before 658](evidence/light-658-before.png) | ![after 658](evidence/light-658-after.png) |
| docket-jei/light | ![before 1198](evidence/light-1198-before.png) | ![after 1198](evidence/light-1198-after.png) |
| docket-jei/list | ![before 658](evidence/list-658-before.png) | ![after 658](evidence/list-658-after.png) |
| docket-jei/list | ![before 1198](evidence/list-1198-before.png) | ![after 1198](evidence/list-1198-after.png) |
| docket-jei/graph | ![before 658](evidence/graph-658-before.png) | ![after 658](evidence/graph-658-after.png) |
| docket-jei/graph | ![before 1198](evidence/graph-1198-before.png) | ![after 1198](evidence/graph-1198-after.png) |
| docket-jei/backlog | ![before 658](evidence/backlog-658-before.png) | ![after 658](evidence/backlog-658-after.png) |
| docket-jei/backlog | ![before 1198](evidence/backlog-1198-before.png) | ![after 1198](evidence/backlog-1198-after.png) |
| docket-jei/picker | ![before 658](evidence/picker-658-before.png) | ![after 658](evidence/picker-658-after.png) |
| docket-jei/picker | ![before 1198](evidence/picker-1198-before.png) | ![after 1198](evidence/picker-1198-after.png) |
| docket-jei/steps | ![before 658](evidence/steps-658-before.png) | ![after 658](evidence/steps-658-after.png) |
| docket-jei/steps | ![before 1198](evidence/steps-1198-before.png) | ![after 1198](evidence/steps-1198-after.png) |
| docket-jei/machine | ![before 658](evidence/machine-658-before.png) | ![after 658](evidence/machine-658-after.png) |
| docket-jei/machine | ![before 1198](evidence/machine-1198-before.png) | ![after 1198](evidence/machine-1198-after.png) |
| docket-jei/design-card | ![before 658 open](evidence/design-card-658-before.png) | ![after 658 open](evidence/design-card-658-after.png) |
| docket-jei/design-card | ![before 1198 open](evidence/design-card-1198-before.png) | ![after 1198 open](evidence/design-card-1198-after.png) |
| docket-jei/design-card | ![before 658 resting](evidence/design-card-resting-658-before.png) | ![after 658 resting](evidence/design-card-resting-658-after.png) |
| docket-jei/design-card | ![before 1198 resting](evidence/design-card-resting-1198-before.png) | ![after 1198 resting](evidence/design-card-resting-1198-after.png) |
| docket-jei/design-card | ![before 658 slideshow](evidence/design-card-slideshow-658-before.png) | ![after 658 slideshow](evidence/design-card-slideshow-658-after.png) |
| docket-jei/design-card | ![before 1198 slideshow](evidence/design-card-slideshow-1198-before.png) | ![after 1198 slideshow](evidence/design-card-slideshow-1198-after.png) |
| docket-jei/design-card | ![before 658 failed](evidence/design-card-failed-658-before.png) | ![after 658 failed](evidence/design-card-failed-658-after.png) |
| docket-jei/design-card | ![before 1198 failed](evidence/design-card-failed-1198-before.png) | ![after 1198 failed](evidence/design-card-failed-1198-after.png) |
| docket-jei/design-card | ![before 658 loading](evidence/design-card-loading-658-before.png) | ![after 658 loading](evidence/design-card-loading-658-after.png) |
| docket-jei/design-card | ![before 1198 loading](evidence/design-card-loading-1198-before.png) | ![after 1198 loading](evidence/design-card-loading-1198-after.png) |
| docket-jei/design-card | ![before 658 answered](evidence/design-card-answered-658-before.png) | ![after 658 answered](evidence/design-card-answered-658-after.png) |
| docket-jei/design-card | ![before 1198 answered](evidence/design-card-answered-1198-before.png) | ![after 1198 answered](evidence/design-card-answered-1198-after.png) |
| docket-jei/design-card | ![before 658 superseded](evidence/design-card-superseded-658-before.png) | ![after 658 superseded](evidence/design-card-superseded-658-after.png) |
| docket-jei/design-card | ![before 1198 superseded](evidence/design-card-superseded-1198-before.png) | ![after 1198 superseded](evidence/design-card-superseded-1198-after.png) |

## Colour audit against da5cd01 and 45457c2

Paths below are under `crates/docket-window/src`. C intentionally replaces the old per-queue rainbow with attention counts, and separates finished from ready. The checked role table in `theme.rs` and `docs/specs/docket.md` supersedes status-only colour. Plain primary titles and lower-contrast supporting text remain. README documents the bundled assets.

- `builds.rs`, `connection.rs`, `connection/global.rs`: unset limits, missing/offline coordinators and warnings orange; work in progress yellow; limit writes, multiple coordinators and failures red.
- `drawer.rs`, `evidence.rs`, `graph/batch.rs`: save, preview, step document and batch failures red; approved batch count uses finished ink.
- `go/view.rs`: capacity, stale claim and pickup warnings orange; working yellow, blocked red, saved/approved finished. A wash identifies the pending batch rather than a green ready stripe. Titles still open tickets. Work approvals wording retained.
- `list/view.rs`, `board.rs`: state colours and marks for rows, headers and cards. Waiting on you orange; backlog muted. `machines/view.rs`: machine counts now use the shared attention treatment rather than four type colours. Refused, pending and confirmed responses have distinct feedback.
- `prose.rs`: signed diff lines and hunk headers restored; ordinary code stays plain.
- `pulls/view.rs`: stale and unknown states warn; ready green, pending yellow, draft muted, conflicts/failures/sent back red, approved finished. Read-only remote approvals, earlier approval, screenshot availability, send-back and save errors included. Approval is distinct from a failed notification.
- `questions/cards.rs`: recorded and completed answers use finished ink, warnings orange, errors red, recommendation and checked choices accent-tinted rather than green. Selected card outline preserved.
- `steps.rs`: retry yellow, delivered finished, uncertain orange, failures red. `timeline/triage.rs`, `timeline/view.rs`: completion and error feedback, waiting and stale claims, idle, commit and status markers match their keys. Creation and note keep distinct shapes.
- `view.rs`, `view/panes.rs`, `view/picker.rs`, `view/picker/shortcuts.rs`, `view/strip.rs`: one project sum, queue breakdown inside, orange badges including hidden pending counts, picker and footer warnings, red outages. Active tabs and project controls use selected surfaces. Overflow arrows retain whole-tab navigation and never select a queue merely by scrolling.
- The old test files for finished work, machine, decision, selection and wake interactions describe behaviour rather than new hues. Retained those interactions; replaced the explicit no-status-colour pull assertion and updated the resize font expectation to the approved 12.5 px. Added bounded rendered checks in `input_tests/colours.rs` and existing fixtures.

## Verification and review

- Standards: compared against 747a923 and isolated this build relative to 8dc1f5a. Scope is window source/tests and assets, README and the spec. No dependency, protected config, lint exception or new state machine. `git diff --check` clean. `docket check` in the main checkout: valid, no errors, existing ticket warnings.
- Spec: reproduced the missing green mergeable stripe before implementation. Inspection caught a clipped remote review action, lost pull number/title selection, divider offset, indistinguishable selected projects and overflow with all four counts. Fixed and retested. The 1198 weather and steps captures show all four queues; 658 uses the narrow pane. The rendered checks cover Board, attention, recommendation, diff, reader errors, idle legend, approval, failure, send-back, step failure and remote refusal. Not every rare warning has a dedicated pixel assertion.
- Design card: before styling, the merged split-pane toolbar wrapped Close onto its own row and image failure clipped the reply actions behind the footer. Both assertions failed before the fix. A second visual check found the Needs you pill still on answered and superseded cards. Reproduced the wrong badge in a rendered test, then limited it to pending, non-superseded work and verified both history views. The shared `compact_button` now wraps long labels, and Retry sits beside the wrapping reason. Verified the action row clears the footer, Close shares the arrows’ row, recommendation and primary choice have accent treatments, and an unavailable preview uses the error tint. Both rendered input tests exercise 658 and 1198, including viewer navigation without answering, unavailable-option blocking, retry, answer, and supersession. The shared toolbar also affects screenshot and local file viewers.
- Risk: no build changes to persistence, public API, wire, shared configuration, dependencies or concurrency. The last merge conflicted only at the input test module list. Kept both `mod colours;` and `mod design;`. No changes to design question transitions, evidence, approval checks or callbacks. Retained docket-of9's single-record Approve path, URL notice and five-key show; no new question or Answered entry. Existing approval, pointer, selection, screenshot and viewer tests passed. Follow-on overlap: docket-oa6 `steps.rs`/steps tests, docket-kln `questions/cards.rs`, docket-of9 `pulls/view.rs`. Reuse `theme/widgets.rs` (font, mono, Icon, pill, mark, spot, state_mark), `Theme::wash/on` and `button_frame` rather than copying presentation code.
- Commits: 81b09fa assets, 08f8981 palette/widgets, 65b8c91 window, e7951ce integration through 7e7fbd3, 738ccdd rendered checks and refinements, 116a2ab integration through e31e288, ab6daf3 counted tab fit and project selection, 3854466 integration through 8dc1f5a, 6289701 design card and viewer, 1f047d5 corrected attention pill. Branch `fix/docket-jei-colours-back`. Clean worktree at verification.

`nice -n 19 env CARGO_BUILD_JOBS=4 RUST_TEST_THREADS=4 scripts/gate.sh` exited 0 on the captured head. Full log in the build worktree at `target/jei/gate-design.log`. The CLI test fixture prints missing evidence/recommendation warnings; no compiler failures. Final output excerpts:

```text
test result: ok. 344 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 29.38s
advisories ok, bans ok, licenses ok, sources ok
lint floor ok (68 entries, 6 crates)
text guard ok (628 tests, 0 expectations)
Ran 10 tests in 0.293s
OK
```

## Try it

Open `builds/docket-jei/design.html` for the original comparison, or view the pairs above. In the coordinator-installed build, try Board → Decisions → Pull requests, then Work approvals. At 1198 px with the default split and single-digit counts, all four queues should be visible; at 658 px switch panes. Check that an orange total opens the breakdown and clicking a work title still opens its ticket. The approved mark should not imply that a notification succeeded.

For the design review, compare the open, failed and slideshow rows. Open a preview, switch options and close it; that alone must not answer. An option with an unavailable image must stay unpickable until Retry succeeds. To repeat: `nice -n 19 env CARGO_BUILD_JOBS=4 RUST_TEST_THREADS=4 cargo test --locked -p docket-window --lib input_tests::design`.

Native GPUI, not a web preview: no unit, owner, URL, database, walkthrough JSON, recording or video. To repeat the main input checks from this checkout: `nice -n 19 env CARGO_BUILD_JOBS=4 RUST_TEST_THREADS=4 cargo test --locked -p docket-window --lib -- colours:: decision_strip wake::steps::clicks`. Fixtures seed temporary checkouts. No desktop window or Herdr terminal launched for these checks. No live installation or live theme-switch verification. The coordinator owns publication, installation and ticket closure; this build did not push or open a PR.
