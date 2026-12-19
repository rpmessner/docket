# docket-4kb.4 — Board design pack

I recommend **Epic bands**. It keeps each ticket next to its epic and progress, shows blockers on the wide board, and fits 16 complete tickets at 658 instead of 6. Pick **Approval first** if finding the next decision matters more than keeping an epic together.

## UI and evidence

From `crates/docket-window/src/board.rs`, `overview.rs`, `theme.rs`, `list/view.rs` and `docs/specs/docket.md` §46 at e8a700d. All three keep the map, current filter controls and finished-epic action. As agreed with t1fx, the second picture at each width is an all-rows comparison, **not** a claim that clicking a tile opens all epics. Normally the six-epic project opens on the map and a tile focuses one epic. Each proposal shows all four open tickets of the first epic in the comparison.

| Whole window | Today | State lanes | Epic bands | Approval first |
|---|---:|---:|---:|---:|
| 658 × 894, Tickets | 6 | 17 | 16 | 18 |
| 1198 × 987, focused Tickets | 16 | 19 | 19 | 19 |

Same height within each comparison, chosen so the bottom edge falls between lines. Counted only full number, full title, state (including a named lane), and approval visible together; no ellipsized titles or IDs. Check means approved, blank means not approved. Today's narrow count by epic: 0+2+2+2; wide: 2+4+3+3+4. Maps show all six epics, no individual tickets. Synthetic fixture: 30 children, five per epic, 5 blocked, 11 ready, 3 building, 11 done hidden by default. Includes docket-dnc.37.17, a 160-character title and a 90-character epic name. The status strip reflects the isolated fixture, not live activity.

Folder: `~/dev/utils/docket-board/.pi/design/docket-4kb.4/`. Each option maps to both `board-658` and `board-1198`; within each change, map then rows. Local baselines only: `board-658/today-658.png`, `board-1198/today-1198.png`. Do not attach those.

### State lanes — lanes-map, lanes-rows

The map aligns state counts down columns to compare epics. The ticket view stacks work by state with dependency details. Easy to scan blockers, but uneven loads leave space under shorter lanes.

board-658
Image: https://github.com/rpmessner/docket/blob/f12a112de797a8d16a802dbd3b491ae6d3cc3a9b/docket-4kb.4/board-658/lanes-map.png?raw=true
Image: https://github.com/rpmessner/docket/blob/f12a112de797a8d16a802dbd3b491ae6d3cc3a9b/docket-4kb.4/board-658/lanes-rows.png?raw=true

board-1198
Image: https://github.com/rpmessner/docket/blob/f12a112de797a8d16a802dbd3b491ae6d3cc3a9b/docket-4kb.4/board-1198/lanes-map.png?raw=true
Image: https://github.com/rpmessner/docket/blob/f12a112de797a8d16a802dbd3b491ae6d3cc3a9b/docket-4kb.4/board-1198/lanes-rows.png?raw=true

### Epic bands — bands-map, bands-rows

Map tiles give each epic a completion strip and labeled counts. The same strip anchors a band of aligned ticket rows. Best for comparing progress without losing parent titles.

board-658
Image: https://github.com/rpmessner/docket/blob/f12a112de797a8d16a802dbd3b491ae6d3cc3a9b/docket-4kb.4/board-658/bands-map.png?raw=true
Image: https://github.com/rpmessner/docket/blob/f12a112de797a8d16a802dbd3b491ae6d3cc3a9b/docket-4kb.4/board-658/bands-rows.png?raw=true

board-1198
Image: https://github.com/rpmessner/docket/blob/f12a112de797a8d16a802dbd3b491ae6d3cc3a9b/docket-4kb.4/board-1198/bands-map.png?raw=true
Image: https://github.com/rpmessner/docket/blob/f12a112de797a8d16a802dbd3b491ae6d3cc3a9b/docket-4kb.4/board-1198/bands-rows.png?raw=true

### Approval first — triage-map, triage-rows

The map places an epic once, by its first applicable group: ready work needing approval, building, blocked, approved and ready, then finished. Counts retain other states. Ticket sections put the four pending approvals first. Mixed epics can have blocked work outside the Blocked map group.

board-658
Image: https://github.com/rpmessner/docket/blob/f12a112de797a8d16a802dbd3b491ae6d3cc3a9b/docket-4kb.4/board-658/triage-map.png?raw=true
Image: https://github.com/rpmessner/docket/blob/f12a112de797a8d16a802dbd3b491ae6d3cc3a9b/docket-4kb.4/board-658/triage-rows.png?raw=true

board-1198
Image: https://github.com/rpmessner/docket/blob/f12a112de797a8d16a802dbd3b491ae6d3cc3a9b/docket-4kb.4/board-1198/triage-map.png?raw=true
Image: https://github.com/rpmessner/docket/blob/f12a112de797a8d16a802dbd3b491ae6d3cc3a9b/docket-4kb.4/board-1198/triage-rows.png?raw=true

## Visual review

Inspected all 14 PNGs at native size. Important composition/type issue fixed: long names squeezed the count matrix and long titles crossed the band edge. Let flex text shrink and wrap, reserving 69 px per matrix cell and 136 px for approval + ID in bands. Fixed partial last lines. No overlapping or cut glyphs found in proposals. Today's narrow epic heading itself clips; baseline left untouched. ImageMagick 8-bit grayscale scan above 102 in the Board body found zero ink in either 16 px side gutter. Clear rows before the bottom strip, map/rows at 658 then 1198: lanes 226/5 and 398/84; bands 244/9 and 508/49; approval 217/4 and 353/230. Baselines 18 and 4. All 14 distinct SHA-256s.

Hierarchy/density: clarified epic vs ticket counts, used four columns for four approvals on wide screens. Proximity (ux-laws): 4–5 px within card groups, 8 px between. Affordance: changed muted ticket numbers to action accent. Colour: state names accompany theme colour; approval uses the List's bundled circle-check. No further visual blockers. Brand lens skipped: no mood/voice/tokens document. No interaction evaluation in this still-only round. Populated view shown; retain existing empty copy ('No open work.', 'Nothing is blocked.', 'No matching epics. Choose All to see every epic.'). No new loading, partial or error states.

## Data
Skipped: no table or column changes.
## State
Skipped: no state table or event changes.
## Flows
Skipped: Data and State skipped. No changes to clicks proposed.

## Standards
Reviewed against e8a700d4fa678c1c11b7b86f750b441e4fdb7342. Test-only hook and fixture under `crates/docket-window/src/board*`. First gate reported `crates/docket-window/src/board/mock.rs: ignored test`. Fixed by running fixture count assertions normally and opting into export only. No lint exceptions. No open important findings.

## Spec
Fixed wrapping and bottom-edge issues above. Three directions, both widths, current controls, all-rows exception and six-epic entry per coordinator. No product build or Try it; interaction, live filters and arbitrary data outside the fixture are not evaluated. No open design-round blockers.

## Risk
No product persistence, wire, public API or shared configuration change. Selection is test-thread local, fixture in auto-deleted temporary directory. No child terminals or desktop windows opened. No push or PR. Local throwaway commits e58dd27608d4a3b64942f8784981c49c0eaff539 and 06814f72be3cb8c05eb369759283d665acb93c0e. Do not merge.

## Verification and handoff
`DOCKET_BOARD_PICTURES=1 cargo test --locked -p docket-window --lib board_pictures`: 1 passed; real GPUI Shell::shot, no HTML or image editing. Regeneration matched all 14 hashes; 12 proposed blobs matched coordinator pin f12a112de797a8d16a802dbd3b491ae6d3cc3a9b. Main checkout `docket check`: valid, no errors; warned Herdr unavailable / liveness unknown. `git diff --check` clean.

Final `CARGO_BUILD_JOBS=2 RUST_TEST_THREADS=2 nice -n 19 scripts/gate.sh` exit 0. Window 462 passed, 0 failed, 0 ignored. CLI fixture emitted missing evidence/recommendation warnings. Final output:

```
advisories ok, bans ok, licenses ok, sources ok
lint floor ok (68 entries, 6 crates)
crates/docket-platform/tests/boundary.rs: OK
text guard ok (812 tests, 0 expectations)
Ran 10 tests in 0.297s
OK
```

Remaining: coordinator presents the pinned options for owner selection, retires this prototype and leaves the ticket open for the selected design.
