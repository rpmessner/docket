# docket-4kb.14 — Tabs

Commits `d03d0114276c97cfa7232ae4ddd4e225ac63c8cf` (tabs) and `6bce433eb404fd3fbf4aafce721dd448abc3c423` (always run capture test) on `feat/docket-4kb.14-topbar-tabs`. Fast-forwarded to `7584215` before the final captures and verification. No push, PR, ticket close, scratch terminal or desktop window.

Local and remote headers use the same Rail tab: blue text, quiet wash and 2 px underline. A lone Local is a status with the monitor, health spot and count, not a tab group. Add machine remains available when Herdr is available. Unreachable machines show their state and cannot be selected; an already selected disconnected machine keeps its status and Retry. The Add form, Refresh, Retry, picker and pin/park actions use the kit. The separate Projects button opens the existing picker. All projects gets a selected tab without a letter mark.

## Evidence

Captured: 758421511cfea3d3dd696118acd99117c276d9b7 6bce433eb404fd3fbf4aafce721dd448abc3c423

Whole-window GPUI captures at 1× under `/home/rpmessner/dev/utils/docket/builds/docket-4kb.14/evidence/`:

- `topbar-658/{before,after}.png` — 658×826. Tickets moves down exactly 44 px. The panel ends at y95 and the ticket frame starts at y102.
- `topbar-1198/{before,after}.png` — 1198×835. Both groups fit on one row. Ticket frame stays at y58.

Same synthetic six epics, 30 tasks, waiting questions and offline work_mac on both sides. Both after images keep skills, herdr, docket, form-engine-next and jazz in order. Local reads 46+ and docket 9+. Compared every RGB pixel with the selected `tabs.png` files. Each header differs at one antialiasing pixel on the j in jazz: (480,75) and (1017,34). The generated question ID also differs at 1198 (x858–963, y202–211). No other differences.

Affordance critique: Before, the current project was truncated at 658 or repeated at 1198. Selection visibility and discoverability were the major issues. After, both selections have the same underline and the Projects label and chevron stay visible beside the tabs. Clickability and action clarity pass: the plus has its own outline, and the unavailable route is named rather than relying on colour. No overlap or clipped row in either after image.

## Standards

Reviewed the range from `2fd6f308348f421de606d9f0131b70f93299d91e`, separating the four integration PRs from this ticket's diff against `7584215`. Fixed long machine rendering functions and replaced unchecked picker height subtraction with saturating arithmetic. Selection is derived from existing machine and project state; arrow input calls existing navigation. No new workflow, lint exceptions, protected files or context-menu edits. No outstanding Critical or Important finding.

## Spec

Fixed two Important findings: wrapping simple Local-only bars unnecessarily hid controls, and promoting the current machine to the front could make Right alternate between two routes. Direct projects now share the Local-only row when measured to fit. Arrow traversal follows stable machine order even when the visible strip promotes the selection. The two groups have one stop apiece; Add machine and Projects are separate stops.

With six waiting projects named by 40-digit zero-padded numbers 0–5, the last selected and three remote routes, 658 and 1198 show 0 and 5 plus `+4 more need you`. At 480 and 520 only 5 and `+5 more need you` fit. The current name's measured layout ends in an ellipsis; the tooltip carries the full name. Existing `rail_measure_list` checks 160-character titles and docket-dnc.37.17 against row and column edges at 520, 548, 658, 1198 and clamped split widths. `card_geometry` checks wrapped board titles down to 480. No open Critical or Important finding.

## Risk

The main risk was stealing the desk's first Tab. Reproduced in board, approval, chooser and step tests, then placed the header group after the desk in traversal order. The focused regression rerun passed (21 passed, 0 failed); final integrated focused run including topbar, machines, projects and text geometry: 40 passed, 0 failed. No changes to persistence, wire formats, public APIs, shared config or concurrency. No change to pin storage or how counts are computed. No other PR reviewed for its own requirements.

## Not verified

No live desktop, real remote connection, screen reader, or manual hover check. The evidence and keyboard checks use the offscreen renderer and input harness. Browser preview, unit/URL, database, seed, walkthrough and video do not apply to this native window.

## Try it

In the coordinator's build, select a project and use Left/Right. The underline should move with the selection. Tab to Projects, press Enter, type a filter and choose a result. The current project stays visible even when the others no longer fit. Try All projects, then switch back. With two machines and five projects, narrow to 658 and widen to 1198: two rows should become one without a repeated project. Check that an unreachable machine is labelled and skipped. Hover the plus for Add machine.

For a repeatable offscreen check from this worktree, run `TOPBAR_OUTPUT="$PWD/.pi/try-tabs" CARGO_BUILD_JOBS=2 RUST_TEST_THREADS=2 nice -n 19 cargo test --locked -p docket-window --lib topbar`. Inspect `.pi/try-tabs/topbar-{658,1198}/window.png`.

## Verification

First `CARGO_BUILD_JOBS=2 RUST_TEST_THREADS=2 nice -n 19 scripts/gate.sh` failed: `text guard violated: crates/docket-window/src/input_tests/topbar.rs: ignored test`. Removed the ignore, made capture run with a temporary destination by default and verified the PNG signature. The seven topbar tests, focused Clippy and text guard then passed. Recaptured both after images. No guard changes.

Final `CARGO_BUILD_JOBS=2 RUST_TEST_THREADS=2 nice -n 19 scripts/gate.sh` exited 0 at `6bce433`. Workspace: 902 passed, 0 failed, 0 ignored, including 533 window tests. The CLI fixture emitted missing-evidence and missing-recommendation warnings. Final output:

```text
advisories ok, bans ok, licenses ok, sources ok
lint floor ok (68 entries, 6 crates)
crates/docket-platform/tests/boundary.rs: OK
test tests::platform_names_stay_in_platform ... ok
text guard ok (911 tests, 0 expectations)
Ran 10 tests in 0.264s
OK
```

`git diff --check 7584215...HEAD` clean; worktree clean. Main checkout `docket check` valid, zero errors, 10 warnings unrelated to this ticket. Remaining: coordinator verification and publication.
