# docket-4kb.25: Timeline keyboard entry

Clean worktree on `fix/docket-4kb.25-timeline-tab`. Fix and tests: `8954fd812346f8ce9bfae60a6d52e2be3d7d2414`. Merged integration tip `8533c85` into `934572e7e45816e50859bc6a9e15738f6f06385d`. No push, PR or ticket closure.

## Cause and evidence

On `289473d`, with only the tests added, `CARGO_BUILD_JOBS=2 RUST_TEST_THREADS=2 nice -n 19 cargo test -p docket-window --locked timeline_tab` failed both fresh 1198 entry and tab switching: `missing Tooltip Still wanted`, with `Tooltip Hide decisions` present instead. Narrow-to-wide already passed.

`prepare_divider` installs desk fallback focus before `prepare_timeline`. Only the narrow layout accepted that fallback, leaving the wide Timeline without a focus handle. Accepting it at both widths fixed fresh entry but still failed from Graph, whose focus handle survived the switch. `timeline/triage.rs` now releases the Timeline handle when hidden and takes focus on entry. Subsequent draws leave focused controls alone. No change to the divider, row actions or layout.

All three focused tests passed. They click Timeline at 1198 and 658, check the three visible actions against the title bounds and follow the focus tooltips through Still wanted, Move to Backlog, Close as stale and Copy number on two rows. They also cover returning from List, Graph and Backlog, resizing 658 to 1198 and F6 then Left moving the divider 10 px.

Separate temporary 1198 probes on fresh Board, List, Graph and Backlog showed four distinct successive focus handles for four Tabs on each. None depends on Timeline's narrow-only focus guard. No other tab changed.

## Review

Reviewed against `289473d5d06b29f04be24cf1aa9b6b5695aa513b`, separating the three upstream PRs from the two-file ticket diff against `8533c85`.

- Standards: no findings. Existing focus lifecycle and headless input harness; all added helpers called, no new kit qualifications or lint exceptions.
- Spec: fixed the Graph switch failure found during testing. No remaining findings.
- Risk: no persistence, API, wire, shared config or concurrency changes in this fix. Divider and row reflow tests passed. No open findings. Unrelated upstream PR internals outside review scope.

## Final gate

`CARGO_BUILD_JOBS=2 RUST_TEST_THREADS=2 nice -n 19 scripts/gate.sh` exited 0 on the merged head. Window: 568 passed, 0 failed, 0 ignored. CLI fixture emitted missing evidence/recommendation warnings. Final output:

```text
advisories ok, bans ok, licenses ok, sources ok
lint floor ok (68 entries, 6 crates)
crates/docket-platform/tests/boundary.rs: OK
text guard ok (946 tests, 0 expectations)
Ran 10 tests in 0.303s
OK
```

`git diff --check` clean. Main checkout `docket check`: valid, no errors, 37 warnings.

## Not verified

No live desktop or installed binary check. Headless GPUI only, using fixture tickets. No scratch windows or terminals started. No browser preview, database, walkthrough or recording applies. Publication and owner trial remain with the coordinator.

## Try it

In a wide window with open tickets, click Timeline first and leave the pointer over the tab. Press Tab: the first row should show all three actions with Still wanted focused. Tab through Move to Backlog, Close as stale, Copy number, then the next row. Repeat from Graph and after widening a narrow Timeline. F6 then Left should move the divider left; Right moves it back. No need to activate any action.
