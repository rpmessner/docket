# docket-4kb.11 — Bookends

## Summary

Tickets: docket-4kb.11

Design: docket-4kb.11 docket-q-b06602a27696825e 9f64ee18e4d1dba2c6f9c170b0f180d83ec64022331ae885c7a6d19dc168aed2 Bookends

Visual change: docket-4kb.11/reader-narrow: At the minimum split the reader fills the Decisions panel inside its frame. Approved has its own row above the two actions.

Visual change: docket-4kb.11/reader-658: The ticket replaces the finder tabs and body below the Tickets/Decisions switch. Only the middle scrolls.

Visual change: docket-4kb.11/reader-1198: The reader replaces the Decisions strip and body. The pinned number and Close sit above a rule that turns blue on scroll. The state and actions share a bottom row.

Branch `feat/docket-4kb.11-reader-bookends`: `8ba233b` implementation and tests, `3b4acff` capture stop, `e2d8780` merge and fit to the inset panels, `b3ce89f` merge Work approvals ledger and shared receipt row. Clean, no push, PR, install or ticket close. No scratch terminals, child agents or desktop windows.

## Evidence

Captured: 2fd6f308348f421de606d9f0131b70f93299d91e b3ce89f5c6d21aa2788aabc19589dc18a3374442

Whole-window GPUI 1× captures in `/home/rpmessner/dev/utils/docket/builds/docket-4kb.11/evidence/`. Each folder has `before.png`, `after.png`, `after-scrolled.png`. Same synthetic timetable on both revisions: 120-character title, six blockers, two dependents, twelve documents, prose and notes. Retook all nine images using archived 2fd6f30 production sources with the test fixture only for before, and the merged b3ce89f worktree for after and after-scrolled. Used separate Cargo target directories to avoid stale binaries. All nine new PNGs were byte-identical to their reviewed counterparts on the previous base; copied and verified each with cmp.

| Folder | Window | Inner reader width | Blank rows above/below ink, rest → scrolled |
|---|---:|---:|---:|
| reader-narrow | 1198×852 | 288 | 5/4 → 9/24 |
| reader-658 | 658×1044 | 644 | 5/9 → 9/19 |
| reader-1198 | 1198×930 | 407 | 5/12 → 9/14 |

Compared to the six picked images:

- The merged panels add a dark well, inset rounded frames around the top, desk and footer, an active blue edge and an 8 px split gap. Captures are 26 px taller than the pick to preserve reader height. Reader top moved down 13 px. Horizontal padding is 10 px in split, 16 px otherwise; body starts 2 px farther left in split, 7 px farther right at 658.
- The current Board beside the split reader groups cards into Blocked and Ready columns with Building above, uses status icons, fuller titles, counts and blocked-by/approval details instead of the mockup's compact rows and summary dots. This is also in before. The top and bottom app controls follow the current frame gutters.
- Rail replaces the outlined Close label with a square × and tooltip. Move to Backlog is 32 px tall rather than 28; Approval uses the Rail chevron and label treatment. Menu opens above the button. The bar positions, rule colors, number, state and action grouping match the pick inside the frame.
- Narrow: “area” moves up one title line. Scrolled starts at dispatch-notes.md rather than platform-changes.md, ending at Why now instead of Leaves alone. At 658 the shorter line measure wraps Why now slightly earlier and shortens the document separator. At 1198 the body matches at rest after translation. At 658 and 1198 the first scrolled document is the same as the pick, about 1 px lower relative to the pane. Stops are document-based, not an exact half-scroll.

## Verification and review

Reproduced the original 39 px exposed navigation and a half-cut status line after a 12 px scroll before implementation. `reader_bookends` now checks the reader's complete inner bounds, fixed header, viewport, footer and Close after wheel input. It inspects the actual PNG across the width for the muted then accent rule, footer line and clear gutters. `reader_header_wraps` measures the number and title line layouts plus bar cells at all three widths, including 160 characters of unbroken W. `reader_returns_to_origin` exercises Escape and Close across Board, List, Graph, Timeline, Backlog, Work approvals and an All projects question, including selected card, scroll and row position. Existing scrolled List and question tests also passed.

UX critique: composition — fixed the exposed strip and ambiguous clipping with opaque surfaces and separated bars. Typography — corrected title leading to 24 px; measured whole lines at the pictured stops. Affordance — fixed the offscreen menu risk by opening upward, kept the disabled state and tested keyboard activation. No remaining reader issues in these captures. No brand lens (no mood, voice or tokens document).

Reviewed against `3bc6d6b97ec2b226d39d84adce152c8cbb89ff7c` and isolated the eight reader/test files against the new base `2fd6f30`. Reviewed the integration changes to reader_feedback and Work approvals navigation: the shared receipt row remains in the footer and approved rows expand before opening.

1. Standards: fixed Clippy findings including prohibited Cell use. The existing desk machine still controls navigation. Reader focus follows its transitions; no new workflow, lint exception or protected edits. No open blocking findings.
2. Spec: fixed split List stealing focus on every redraw (`view.rs:281`, coordinator authorized reader_keys only). Tab now reaches Close and both actions, and List accepts typing, arrows and Enter on return. Updated two tests that used covered tabs. Per t259 via t1fx, panels own the frame, Bookends owns placement inside it. Resolved `view/panes.rs` and `drawer.rs` conflicts retaining frame insets and document-viewer padding. No open blocking findings.
3. Risk: no persistence, public API, wire, shared config or concurrency changes. Rail clicks call existing approval handlers, not duplicate key handlers. Focused tests including build lock, approval overlay, Move/Undo, scrolled List panel edge checks and the ledger suite: 41 passed, 0 failed. Before merge rerun `cargo test --locked -p docket-window reader_park` if the base moves.

Final `CARGO_BUILD_JOBS=2 RUST_TEST_THREADS=2 nice -n 19 scripts/gate.sh` exit 0 on b3ce89f. Window 513 passed, 0 failed. Advisories, bans, licenses, sources OK; lint floor 68 entries/6 crates; platform boundary passed; text guard 891 tests, 0 expectations; Python 10 OK. CLI fixtures printed missing evidence/recommendation warnings, no compiler warnings. Main checkout `docket check`: valid, no errors; unrelated claimed/nothing running warnings for docket-4bo.13, docket-4kb.3 and docket-4kb.13. `git diff --check` clean. No implementation work remaining.

## Not verified

No live desktop, assistive technology or manual tooltip inspection. The number carries the full title in its tooltip and accessible label in `drawer.rs`. Scrolling does not snap to whole lines; a partial line can appear inside the clipped viewport, not across the bar. No browser preview, service, database, walkthrough JSON or video applies to this native offscreen build.

## Try it

After coordinator install, open a long ticket from List at 1198, drag the divider to the smallest Decisions pane, then scroll past the title. Expect no Decisions tabs, a blue rule below the number, and both actions at the bottom. Hover the number for the title. Tab to Approval and press Enter; the menu opens upward. Escape dismisses the menu, a second Escape returns to the same List. At 658 open from Board and click ×; the same Board should return. No need to change any approval.

For offscreen reproduction from this worktree: `out=$(mktemp -d); DOCKET_BOOKENDS="$out" CARGO_BUILD_JOBS=2 RUST_TEST_THREADS=2 nice -n 19 cargo test --locked -p docket-window reader_bookends`. The six after PNGs are in `$out`.
