# docket-q90 · Layout B

New and legacy waiting cards now show the proposal before their actions. The two shaded scope boxes preserve bullets, and the risk stays in the queue’s scroll area. Incomplete proposals show Not ready, list the gaps and retain only the Backlog action. Approve all ready counts and previews only eligible complete legacy tickets, with a separate not-ready count. Core still checks revisions under lock.

## Try it

From `/home/rpmessner/dev/utils/docket-scopecard`:

```sh
export DOCKET_SCOPE_FIXTURE="$(mktemp -d)"
CARGO_BUILD_JOBS=4 RUST_TEST_THREADS=4 nice -n 19 cargo test -p docket-window --locked --lib scope_card
printf '%s\n' "$DOCKET_SCOPE_FIXTURE"/*.png
```

Expect four passing tests and eight whole-window shots. In mix, check that the red line names both gaps and only the next card offers Approve. In risk, check that all four paragraphs precede the buttons. The 510 px tall input test scrolls to and clicks both actions in separate scratch queues. Native GPUI, no browser preview, service, URL, database, walkthrough or video. No live window or scratch terminals started.

## Evidence

Under `/home/rpmessner/dev/utils/docket/builds/docket-q90/evidence/`. Same synthetic input per pair, base 476f9ea plus capture harness vs merged build 743d730 (subsequent commit only changes input tests). Offscreen 2× renders cropped at logical size. 1198 leaves 418 px for Decisions. All 16 PNGs have distinct SHA-256 hashes and none matches either mockup option.

Compared with the selected layout-b.png files at half size: GPUI type rasterization is softer, title and button metrics differ slightly, ready pills are about 3 px narrower, and the theme’s scope washes differ slightly in shade. Bullets are smaller dots. No answer or action is cut off in the after crops. Specific differences:

| Before | After | Comparison to Layout B |
|---|---|---|
| [full-658](evidence/full-658/before.png) | [658×532](evidence/full-658/after.png) | 3 px taller. Risk wraps before “rather” instead of “than”. Design notice and buttons sit about 3 px lower. |
| [full-1198](evidence/full-1198/before.png) | [418×625](evidence/full-1198/after.png) | 5 px taller. Two-line title has more leading. Answer line breaks match; notice and buttons about 5 px lower. |
| [risk-658](evidence/risk-658/before.png) | [658×626](evidence/risk-658/after.png) | Same height and line breaks. Upper rows about 2–3 px lower; paragraph spacing brings actions back into alignment. |
| [risk-1198](evidence/risk-1198/before.png) | [418×698](evidence/risk-1198/after.png) | Same height and line breaks. Same small vertical shifts as risk-658. |
| [mix-658](evidence/mix-658/before.png) | [658×831](evidence/mix-658/after.png) | 5 px taller. Bulk button slightly narrower, gap line about 3 px lower. Second age 4d instead of 3d: fixture uses equal dates for ID ordering. |
| [mix-1198](evidence/mix-1198/before.png) | [418×849](evidence/mix-1198/after.png) | Same 5 px increase, button, gap and age differences. Check wraps before “in Downloads.” as pictured. |
| [new-658](evidence/new-658/before.png) | [658×481](evidence/new-658/after.png) | 3 px taller. No unrelated Questions or Pull requests badges in fixture; tabs shift left. Work approvals still shows 5. |
| [new-1198](evidence/new-1198/before.png) | [418×477](evidence/new-1198/after.png) | Same 3 px increase and absent badges. Answered fits instead of the overflow arrow. |

## Review

Reviewed against 476f9ea42c63f8bb641ea79beba1a4dd28e98357, separating the requested upstream merge from the eight q90 files.

### Standards

Fixed a wildcard Gap match and test-only lint warnings. The card uses core’s ordered Verdict directly. No new workflow state, exceptions, protected config edits or product dependencies. No open findings.

### Spec

Fixed the interim Ready for review pill on inline approved receipts. Tests cover answer order, gap names, missing Approve, complete-only mixed confirmation, New and legacy concurrent edits, repair and reload, reader, scrolling, parking and Undo at the queue seams. The first gate exposed three step tests clicking below the viewport. They now scroll to Approved; focused rerun passed 16/16. Earlier queue fixtures also needed more height. No open functional findings. Minor visual differences above.

### Risk

No changes to persistence, wire, shared config or public APIs in q90. Stale individual and batch clicks still reach the locked core checks: unseen_changes_refuse_new_and_legacy_approval and go_tab_batch_only_marks_the_reviewed_waiting_set passed. Mixed confirmation wrote three marks and left atlas-37 unmarked. Approved, pickup and step tests passed. No open findings. Declined to judge unrelated remote ticket implementation brought in by the coordinator-requested merge.

## Verification

`CARGO_BUILD_JOBS=4 RUST_TEST_THREADS=4 nice -n 19 scripts/gate.sh` exited 0 after the test fixes. Log: `.pi/q90-final.log` in the worktree. CLI fixture printed missing evidence and recommendation diagnostics; no Rust build warnings. Final output excerpts:

```text
test result: ok. 405 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out
advisories ok, bans ok, licenses ok, sources ok
lint floor ok (68 entries, 6 crates)
crates/docket-platform/tests/boundary.rs: OK
text guard ok (730 tests, 0 expectations)
Ran 10 tests in 0.305s
OK
```

`git diff --check` clean. Main `docket check` valid, zero errors, nine unrelated claimed/nothing-running warnings. Worktree clean.

## Not verified

No live owner session, real approvals, installation, browser or macOS checks. No new assessment of remote workflows. Coordinator owns publication and ticket close.

## Commits

- ceda7c9d7f74328555f735ad59946604189b7e2d — proposal cards, counts and tests
- 743d7308fe03d3c828861b32c922b14c23b02785 — merge origin/feat/docket-2nt-approved-work at e81b82c
- deac59ae9933ea15b83ee966dea6319265a88793 — scroll to parking and approved step controls in tests
