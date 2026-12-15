# docket-phy — ready for coordinator review

`fix/docket-phy-narrow-window`: 25da26e, cc57088. `git merge origin/feat/docket-dnc.37.3-split-desk` reported already up to date; ancestor check passed. No push, PR, merge to main or ticket close. The pre-existing untracked `tickets/docket-phy.md` is untouched.

## Captures and findings

Paths below are relative to `/home/rpmessner/dev/utils/docket-narrowwindow`. Keep the PNGs before retiring this checkout. These are offscreen GPUI renders at 2× using made-up tickets and fake Herdr, height 689 logical px. Measured card fill in the PNGs and tested rendered hit bounds.

| Width | Before | After | First card y |
| --- | --- | --- | --- |
| 658 | `target/phy-before/watch-global-ended-658.png` | `target/phy-verified/watch-board-658.png` | 275 → 225 (39.9% → 32.7%) |
| 1198 | `target/phy-before/watch-global-ended-1198.png` | `target/phy-verified/watch-board-1198.png` | 227 → 177 |

The focused Board already had **Epic map**, not the repeated Board heading. Kept it and removed the remaining fallback heading on grouped/no-map boards. The empty dashes and three launch controls were still present. Reduced padding without shrinking buttons, kept zero counts in the legend and omitted columns empty across the board. Mixed rows retain alignment. The initial rendered test failed at y=275 with a 198px-wide hit target. It now checks both widths, the inset, >600px width, zero counts and no simultaneous global resume.

## Coordinator proposal (implemented in spec decision 43)

Hick’s law: one scope at a time, one relevant action in the footer. Project picker → All projects selects the global scope. Go no longer duplicates Start; the footer keeps the launcher hint and recheck. Long warning text can wrap rather than clip.

| Scope/status | Footer and action |
| --- | --- |
| None running | Project absent → Start coordinator |
| Own | Name focuses its address; beside a warning use Focus without repeating the name |
| Ended | Age and fallback if any → Resume coordinator |
| Covered | Global address covers project → Start coordinator locally |
| Covered, dead label | Same plus terminal and label removal warning → Start coordinator locally (`target/phy-verified/watch-dead-label.png`) |
| Parked | Parked, no action |
| All projects | Global missing/present/ended → Start/Focus/Resume |

Choose stays in Go. Offline, conflict, missing launcher and watch-only do not offer unsafe actions. Fresh starts remain available through the launcher, not a second window button; README lists commands.

## Standards

Reviewed `git diff 22823c52c967efce78b3fe6e6bb81fbf96837bab...HEAD` locally. Kept existing machines and launcher checks; no new state, color roles, lint exceptions or protected edits. Simplified focus presentation during review. No open findings.

## Spec

Fixed a repeated coordinator name beside stale-address warnings; both rendered resume and focus tests cover it. More project shortcuts now fit at 658, so the overflow interaction is also tested at 520. No open acceptance gaps. Card placement, Go wording and remote controls were outside this review.

## Risk

No persistence, public API, wire, shared config or concurrency changes. Rendered tests exercised exact fake launcher arguments, route changes, parked silence, global vs project scope, dead labels and Go retry. Real coordinator launches were deliberately not attempted. No scratch terminals or desktop windows started or left open.

## Verification

`nice -n 19 env CARGO_BUILD_JOBS=4 RUST_TEST_THREADS=4 scripts/gate.sh` exited 0. Full output: `target/phy-gate.log`. Window: 319 passed, 0 failed. Final checks:

```text
advisories ok, bans ok, licenses ok, sources ok
lint floor ok (68 entries, 6 crates)
crates/docket-platform/tests/boundary.rs: OK
text guard ok (540 tests, 0 expectations)
Ran 10 tests in 0.269s
OK
```

Five final capture tests passed. `git diff --check` clean. Main checkout `docket check`: valid, no errors; unrelated claimed-but-not-running warnings. Remaining: coordinator publication and owner review.

## Try it

Compare the PNG pairs above. To regenerate after shots from this worktree:

```sh
shots=$(mktemp -d)
nice -n 19 env CARGO_BUILD_JOBS=4 RUST_TEST_THREADS=4 DOCKET_WATCH_SHOTS="$shots" cargo test -p docket-window --locked -- compact_board covered_coordinator_warning ended_coordinator coordinator_controls global_controls
printf '%s\n' "$shots"
```

After coordinator install, open a project with one Ready ticket at 658×689. Expect the card across the pane above the one-third line and Blocked (0) in the legend. Switch to All projects: the footer should replace local controls with the global one. No launch needed. Native window only: no browser preview, database, walkthrough or recording applies.
