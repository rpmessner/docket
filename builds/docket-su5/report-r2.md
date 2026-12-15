# docket-su5 — Same tabs

Decisions now uses the ticket row and its 35 px tabs, 12.5 px labels and selected surface. Pending counts keep the 9+ cap. Answered keeps its exact parenthesized total in a muted chip. The 24 px coordinator button has 10 px side padding. Only the name can shorten. Below 280 px the connected footer reclaims gutter space.

## Try it

After coordinator install, open a connected project in `docket ui`. At 1198 px, compare Questions with Board and use › to reach Work approvals and Answered. At 658 px choose Decisions: all five fixture tabs fit. Narrow the window to 240 px: check that the C and colon stay visible, `docket` fits and a longer name keeps both ends. Click the button to focus the same coordinator.

Native GPUI, no browser preview, unit, owner, URL, database, seed, walkthrough or video. For the isolated tests in docket-tabs: `CARGO_BUILD_JOBS=4 RUST_TEST_THREADS=4 nice -n 19 cargo test --locked -p docket-window --lib -- wake::chrome colours:: wake::steps::clicks` (6 passed).

## Evidence

Relative to this report. Each pair uses the same offscreen 2× session fixture, fake live coordinator, Builds 0/8 and synthetic tab counts 3, 0, 12, 2, 259. The capture-only count overrides were removed before the gate. Before is 86b7fa1461e1aaced386c443807f9809827cf7df with the fixture; after is the implemented layout before helper extraction. Tab and footer crops omit the intervening body. All 14 pixel signatures are distinct from one another and from both mockup sets.

| View | Width | Before | After |
|---|---:|---|---|
| Questions | 1198 | [before](evidence/questions/before.png) | [after](evidence/questions/after.png) |
| Your steps | 1198 | [before](evidence/steps/before.png) | [after](evidence/steps/after.png) |
| Pull requests | 1198 | [before](evidence/pulls/before.png) | [after](evidence/pulls/after.png) |
| Work approvals | 1198 | [before](evidence/work/before.png) | [after](evidence/work/after.png) |
| Answered | 1198 | [before](evidence/answered/before.png) | [after](evidence/answered/after.png) |
| Narrow Questions | 658 | [before](evidence/narrow/before.png) | [after](evidence/narrow/after.png) |
| History | 658 | [before](evidence/history/before.png) | [after](evidence/history/after.png) |

The base clipped both ends of `Coordinator: docket` at 240 px (`docket-tabs/.pi/t.png`). Red tests measured 28 vs 35 px tabs and 30 vs 22 px inside the button border. Green tests check the actual name layout, prefix and name bounds at 240, 260, 280, 658 and 1198 with both names; selected tab height, font, colour and bottom alignment at both desk widths.

### Differences from Same tabs

- Wherever Pull requests is visible, `9+` replaces literal `12`, slightly shifting following tabs. Arrow counts still sum actual pending items. Visible selections and arrow positions by group match the pick.
- Steps, Answered and History show GPUI's measured `form-engi…und` rather than hand-cut `form-en…ground`. Separately laid out prefix and name leave the button about 1 px wider for both names.
- The 1198 crops show the top edge of a fixture control beneath Board instead of the mockup's thin line, and under Work approvals in that selection. The narrow fixture has a flat body edge. These are slivers of the omitted body, not new controls.

## Review against 86b7fa1461e1aaced386c443807f9809827cf7df

- **Standards — ready.** Shared `tab_row` and `coordinator_button` extracted to address lint findings. No new state, lint exceptions, dependencies or protected edits. No open findings.
- **Spec — ready.** Updated two checks that assumed four pending tabs fit simultaneously. They now reveal hidden tabs and verify bounds and counts. No open findings.
- **Risk — ready.** Only presentation and tests changed. Existing strip measurement uses the same button as rendering. Scroll/resize, step clicks and coordinator controls passed; focus still checks the original address. No persistence, public API, wire, config or concurrency changes. No open findings.

## Verification

`CARGO_BUILD_JOBS=4 RUST_TEST_THREADS=4 nice -n 19 scripts/gate.sh` exited 0. Window: 401 passed, 0 failed. Final output excerpts (full log `docket-tabs/.pi/gate.log`):

```text
advisories ok, bans ok, licenses ok, sources ok
lint floor ok (68 entries, 6 crates)
crates/docket-platform/tests/boundary.rs: OK
text guard ok (722 tests, 0 expectations)
Ran 10 tests in 0.266s
OK
```

`docket check` in the main checkout: valid, no errors; unrelated claimed-ticket warnings. `git diff --check` passed. Worktree clean. No scratch terminals or desktop windows started.

## Not verified

No live desktop, real coordinator or owner project was used. Did not check other font installations or combinations of stalled and limit warnings at 240 px. Coordinator owns integration, publication, install and ticket close. Upstream advanced seven commits since the pinned base.

## Commits

- b3a43ab5ace16650ae03ce06bd0cc896a9d7d601 — Decisions tabs and counts
- 337b6f2e1851d5739fe69a9fdc1c30dafdc05006 — coordinator label and footer
