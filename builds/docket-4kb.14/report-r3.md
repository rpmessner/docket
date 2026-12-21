# docket-4kb.14 — PR 244 integration fix

Merged `origin/feat/docket-dnc.37.3-split-desk` at `1ac434d` into `feat/docket-4kb.14-topbar-tabs`. Commit `9266ede7132480258b4025c85e1ea74c65184c89` reuses the existing `kit` import for `primary` and `State::Rest` at `crates/docket-window/src/machines/view.rs:1016`. No push. Worktree clean. No scratch terminals or desktop windows.

## Evidence

Captured: 1ac434d970db6621fd9838393bb47fb98e8b1997 9266ede7132480258b4025c85e1ea74c65184c89

Fresh whole-window GPUI captures at 1× in `~/dev/utils/docket/builds/docket-4kb.14/evidence/`:

- `topbar-658/{before,after}.png` — 658×826. The five projects fit in order on the second row below the machines, using 44 px more than before.
- `topbar-1198/{before,after}.png` — 1198×835. One row. The only before/after pixel differences below the header are the generated question ID (x857–963, y202–211).

Before used the archived `1ac434d` source with the same capture fixture as after: six synthetic epics, 30 tasks, five projects, offline work_mac. Compared every RGB pixel to the picked `tabs.png` files. Each header differs at one antialiasing pixel on the j in jazz, (480,75) and (1017,34). No other differences at 658. At 1198 both sides include the merged toggle icon instead of “Focus tickets”, a different generated question ID, and the regrouped question card: inset recommendation and underlined evidence with document icon, smaller Accept, answer field and actions lower, grouped secondary actions and taller card. These changes come from PRs 241 and 242, not the top bar.

Affordance review: both selections use the same blue underline and text. Unreachable is explicit, the plus remains separate, and Projects has its own label and chevron. No overlap or clipping in the captured rows.

## Standards

Fixed both unused qualifications without lint exceptions. `git show --remerge-diff` shows only that call and rustfmt's wrapping. `git diff --check 1ac434d...HEAD` clean. No outstanding findings.

## Spec

Both widths recaptured against the requested tip; selected tabs, counts and picker placement match the previous round. No outstanding findings.

## Risk

No change to the question action or its listener, persistence, wire formats, shared configuration, public APIs or concurrency. Clippy with warnings denied passed. All seven top-bar tests passed, including keyboard traversal and overflow. Integration verified by the full gate.

## Verification

`CARGO_BUILD_JOBS=2 RUST_TEST_THREADS=2 nice -n 19 scripts/gate.sh` exited 0. Workspace: 908 passed, 0 failed, 0 ignored (539 window tests). CLI fixtures emitted missing evidence and recommendation warnings, not compiler warnings.

```text
advisories ok, bans ok, licenses ok, sources ok
lint floor ok (68 entries, 6 crates)
crates/docket-platform/tests/boundary.rs: OK
test tests::platform_names_stay_in_platform ... ok
text guard ok (917 tests, 0 expectations)
Ran 10 tests in 0.252s
OK
```

## Not verified

No live desktop, real remote connection or manual hover check. Native GPUI: no browser preview, database, seed, walkthrough or recording. Coordinator owns publication.

## Try it

In the coordinator's build, switch projects with Left/Right and Tab to Projects. Enter opens the filter. Check that the blue underline moves and the selected project stays visible. With two machines and five projects, resize from 658 to 1198: two rows become one without repeating the selected project. The hide-Decisions icon stays on the ticket tab row.

To reproduce offline: `TOPBAR_OUTPUT="$PWD/.pi/try-r3" CARGO_BUILD_JOBS=2 RUST_TEST_THREADS=2 nice -n 19 cargo test --locked -p docket-window --lib topbar`. Inspect `.pi/try-r3/topbar-{658,1198}/window.png`.
