# docket-4kb.17 — Grouped

Built on `feat/docket-4kb.17-detail-grouped`. Clean worktree. No push, PR, ticket close, scratch terminals or desktop windows.

Captured: a5f7de3d12923a8e0ec0ad565f48a89f28c9bf8f 39417f827deeb5b3f94dd3d3c32a86f9cfd86a06

Commits: `a950b51` steps and Rail helpers, `fc338d1` pull details and measurements, `2ebb91e` Refresh traversal in the order test, `0023f82` command drag-copy, `39417f8` integration merge. Owner pick: Grouped, docket-q-4ae8329c8ecbc14d.

## Changes and evidence

Whole windows via GPUI `Request::Shot` with `capture_motion`, scale 1. Same made-up data on both sides using a temporary test fixture adapted from the design round, removed before the gate. Verified all ten files against the final captures. Under `builds/docket-4kb.17/evidence/`, each folder contains `before.png` and `after.png`:

- `steps-658` (658×1100), `steps-1198` (1198×1100): paired pictures with caption and zoom icon, named document link, image Retry, wrapped command with fixed Copy/Copied slot, Result above draft, delivery receipt and counted history.
- `pull-detail-658` (658×1420), `pull-detail-1198` (1198×1360): blocking and advisory runs, right-hand change disclosure, passive evidence strip, captioned Before/After previews. The six checks show only the two failures and one running advisory.
- `pull-list-658` (658×950): labelled busy Refresh and screenshot links, same run and evidence controls. No Refresh inside a pull or manual delivery Retry.

### Differences from the pick

- All five: integrated top bar now highlights alpha with a blue line and shows Projects rather than repeating alpha in the picker. Wide captures have the integrated ticket-pane toolbar icon instead of the old Focus tickets label.
- Both steps views: the ticket link uses the kit face and the document link has slightly different padding. Copy reserves the wider Copied width, so the actual spaces and line endings differ from the mock's fixed gaps. Still three lines. The real draft retains its multiline height, moving the buttons, second card and history down. No change to their order.
- Both detail views: one continuous dark status strip with green icons and text, no three tinted button faces. Smaller gap around the change count; the strip and lower grid start slightly higher. Preview captions use the real alt text. The preview artwork reflects the sample kit images.
- Pull list: #7 now precedes #8 under integration's action ordering. Screenshot links sit in a flatter dark group, with slightly tighter spacing and less vertical padding. The checking summary reserves space for the count disclosure. Card and help positions differ; the approval controls themselves are unchanged.

## Review

Standards — reviewed against `1ac434d970db6621fd9838393bb47fb98e8b1997`, isolating our 12 files against `a5f7de3`. Fixed redundant qualifications/clones, long render functions and a disallowed fallback. No guard, lint, dependency or protected changes. No unused helpers or warnings in the combined build. Existing state transitions remain in place.

Spec — fixed the original command overrun, narrow receipt/document overflow, a clipped pull-title ellipsis, and the newly focusable Refresh shifting the keyboard traversal. Verified 160-character command and title with docket-dnc.37.17 at the minimum split (1000 window clamped to 300), 658 and 1198. The test measures argument endpoints against Copy, title against ticket, and Copy against its box before/after feedback. Keyboard and mouse copy and full drag-selection return the exact command. Retry restores a failed picture, each picture opens the corresponding viewer entry, and View run records the original URL. The integrated order test traverses Refresh and disclosure before the first approval. Approval geometry tests pass; no change to `pulls/view/actions.rs` against the captured base.

Risk — review found a real clipboard regression: selectable argument blocks added newlines on drag-copy. Reproduced, then fixed with the coordinator-authorized continuation flag in `selection.rs`. Only subsequent pieces of a step command line opt in. Existing selection tests verify newline joining across step fields and document paragraphs. No persistence, wire, public API, shared configuration or concurrency change. No open Critical or Important findings.

UX critique (affordance) — clickability: fixed the misleading three-button status treatment with one unbroken strip, default cursor and no focus, hover or press listeners. State visibility: fixed the major command overlap and kept busy labels in place. CTA clarity: pass; primary step action remains filled and failed approval stays disabled with its reason. Discoverability: pass; tools keep words and icons and only disclosures carry chevrons. Brand lens skipped; no brand guide in scope.

## Verification

`CARGO_BUILD_JOBS=2 RUST_TEST_THREADS=2 nice -n 19 scripts/gate.sh` exited 0 on `39417f8` after integration. CLI sample warnings for missing evidence and recommendation. Final output excerpts:

```
test result: ok. 556 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out
advisories ok, bans ok, licenses ok, sources ok
lint floor ok (68 entries, 6 crates)
crates/docket-platform/tests/boundary.rs: OK
test tests::platform_names_stay_in_platform ... ok
text guard ok (934 tests, 0 expectations)
Ran 10 tests in 0.241s
OK
```

`git diff --check` clean. Main checkout `docket check`: valid, no errors, seven unrelated warnings.

## Not verified

No live forge or notification delivery, real desktop, screen reader, macOS, or exhaustive manual keyboard sweep. Verification used offscreen input tests and fixtures. No browser app, preview unit, URL, database, walkthrough or recording applies. Coordinator owns publication and installation.

## Try it

After installation, open Decisions → Your steps and expand a step with a long command. Narrow the pane: Copy stays at the right. Paste into a text editor, then compare with selecting the command and copying it manually. Open each picture to check the starting image. Under Pull requests, refresh and open a pull with design evidence. Expand the change count: Tickets, Design and Captured should read as status, not controls. Tab through the links and open a Before or After picture. No approval is needed to try these checks.
