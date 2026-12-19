# docket-4kb.9 — Backlog design round

I recommend **all-marked**. The owner can see why nine tickets need a decision and act without leaving the tab. “Approve epic + 8” makes the scope explicit. **all-flat** gives titles more room but adds a step to every decision.

## Reproduction

Before changing the view, I opened a real headless GPUI window on a temporary Git repository. It had an unapproved epic, eight new children and two tickets kept via `keep_backlog`. Five finished epics with four closed children each brought the fixture to 36 tickets across six epics. No owner data or desktop window used. The fixture checked `backlog()` = 11, `new_tickets()` = 9, `decided_backlog()` = 2.

| Scope | Backlog today | Work approvals today |
| --- | --- | --- |
| docket | Count 2. Open, Approve or Close as stale on either kept ticket. No way to see or act on the nine from this tab. | Count 9. Scroll through “New, needs your decision”, open a title, review the proposal, Approve or Keep in Backlog on each complete proposal. Epic says 8 open tickets. Neither kept ticket appears. |
| All projects | Count 2, under docket 2. Same kept actions and same nine omissions. | Count 9. “Choose a project to review work approvals.” The docket row says 9 ready, 0 approved. Choose it first; no individual decisions on this screen. |

`decided_backlog` filters out `needs_decision` in core. The window uses it for IDs, project totals and rows in `backlog.rs`, and independently for the tab count in `view/panes.rs`. With only the nine, that leaves zero rows. With two kept, the observed result was two, not zero.

## Design pack

Folder: `~/dev/utils/docket-backlogtab/.pi/design/docket-4kb.9/`. Local comparisons only: `project-today`, `all-today` (Backlog), `project-work`, `all-work` (Work approvals), each with `today-658.png` and `today-1198.png`. Do not attach these eight.

Data: skipped, no table or column change. State: skipped, no new event or transition. Flows: skipped because Data and State are skipped. UI: both options show Backlog (11) with nine pending and two kept. Work approvals remains at nine. No new empty, loading, partial or error state; retain existing feedback and permissions. After Keep the ticket remains without its new mark; after approval it leaves Backlog. Static designs only, not wired actions.

### all-marked → backlog-658, backlog-1198

New, not decided (9) above Kept in Backlog (2). Row actions; the epic approval includes its eight children.

Image: https://github.com/rpmessner/docket/blob/1e60341f3a042c2b51db559fab32fe8e99ddef74/docket-4kb.9/backlog-658/all-marked.png?raw=true
Image: https://github.com/rpmessner/docket/blob/1e60341f3a042c2b51db559fab32fe8e99ddef74/docket-4kb.9/backlog-1198/all-marked.png?raw=true

### all-flat → backlog-658, backlog-1198

One list. Nine New badges; Open to decide leads to Approve and Keep in Backlog in the opened ticket. The reader itself is not pictured.

Image: https://github.com/rpmessner/docket/blob/1e60341f3a042c2b51db559fab32fe8e99ddef74/docket-4kb.9/backlog-658/all-flat.png?raw=true
Image: https://github.com/rpmessner/docket/blob/1e60341f3a042c2b51db559fab32fe8e99ddef74/docket-4kb.9/backlog-1198/all-flat.png?raw=true

## Inspection and measurements

Inspected whole windows at output size. The real 2× renders were scaled uniformly to logical pixels, not cropped or annotated. The fixture includes `docket-dnc.37.17`, a 90-character epic and a 160-character title. All 44 proposal rows passed GPUI bounds checks: ≥16 px between title and first control, separate button bounds, rightmost control inside window, last title above footer. No overlap, mid-glyph clipping or spill seen.

| Option | Window | Minimum title-to-control gap | Last title bottom / footer top (px) |
| --- | --- | ---: | ---: |
| all-marked | 658 × 1240 | 17 | 1154 / 1208 |
| all-marked | 1198 × 940 | 155 | 863.5 / 908 |
| all-flat | 658 × 1110 | 17 | 1059.5 / 1078 |
| all-flat | 1198 × 940 | 294 | 791.5 / 908 |

UX critique: hierarchy and colour (minor, fixed): nine filled actions competed; only the epic action now has solid accent, secondary outlines use theme muted. Affordance (important, fixed): replaced ambiguous “Approve all 9” with “Approve epic + 8”. Typography (minor, fixed): a lone final word on the widest title prompted a 740 px measure. Composition and density: no remaining overlap or grouping issue. Proximity: 8 px between related actions, at least 16 px from the title. Brand lens skipped: no mood, voice or tokens document. Flat trades immediate action visibility for reading room.

## Review and verification

Throwaway commit `2f001387edc84e94eb79e1b7d3265224ee6ccca5` against `e8a700d4fa678c1c11b7b86f750b441e4fdb7342`. Never merge. Only the four images are pinned. No child terminals, previews or live windows.

- Standards: fixed capture fixture lint failures and extracted the heading. Test-only presentation, no state machine change. No open findings.
- Spec: both options and widths verified. All four repeated renders were byte-identical to the originals; `git show` of each pinned PNG matched the corresponding local PNG via `cmp`. No open mockup findings.
- Risk: no public API, wire, shared configuration, concurrency or real persistence changes. Test-only selector; normal path retains `decided_backlog`. Existing `new_backlog_decisions` passed. Do not reuse the fixture-specific child count for production.
- Not verified: actual proposed actions, undo and permission handling belong to the real build after the owner picks an option. No product deployment.

Focused `cargo test -p docket-window --locked --lib backlog_pictures` passed for baseline and both options. Main checkout `docket check`: valid, no errors; unrelated claimed/nothing-running warnings for docket-4bo.13 and docket-4kb.6.

Final `CARGO_BUILD_JOBS=2 RUST_TEST_THREADS=2 nice -n 19 scripts/gate.sh` exited 0. Rust test summaries totalled 804 passed, including 462 window tests. Log: `.pi/gate.log` in this worktree.

```text
advisories ok, bans ok, licenses ok, sources ok
text guard ok (812 tests, 0 expectations)
Ran 10 tests in 0.470s
OK
```
