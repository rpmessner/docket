# docket-dnc.37.25 — Ready for coordinator verification

Commit `498dbcd84aa0d25352d2a6dffa8bdfade34ca13a` on `fix/docket-dnc.37.25-picker-badges`. No push. Ticket in progress for coordinator close-out.

At six or more projects, the header shows waiting projects after pins, sorted by total pending count then name. Buttons use the picker’s four badge categories. Whole buttons fit in one row; the overflow opens the same searchable picker with hidden waiting projects first. Decision 44 updated. Per t1fx clarification, direct buttons through five, quiet pins and selected badge behavior stay. No change to All projects scope.

## Evidence

Headless GPUI, six fictional projects. Both new width tests failed before the change (missing project-05). Seven picker tests pass, including quiet pin priority and the unchanged five- and twenty-project cases. The final captures match the reviewed after images pixel for pixel.

- `evidence/before/{658,1198}-badges.png`
- `evidence/final/{658,1198}-badges.png`, `evidence/final/658-overflow.png`
- `evidence/gate.log` (complete gate output)

UX information density: before, content priority and progressive disclosure failed because all three waiting projects were hidden. After, both pass: three visible at 1198, one plus an explicit count of two hidden at 658. Cognitive load and scanning pass: names and badges stay together in one row. Serial position effect: the largest queue leads the unpinned shortcuts; the omitted queues lead the overflow menu.

## Review against 5cbda1c0f0e9ccdd28918cae932bd92ba20fa59a

- Standards: fixed a Clippy test-binding warning before commit. Used the existing GPUI measurement pattern, shared badge calculation and picker opening logic. No open findings.
- Spec: preserved direct buttons and quiet pins per clarification. Reserved room for the first onboarding request and allowed long picker text to shrink. Rendered tests verify order, bounds, direct selection and Enter on overflow. No open findings. Ticket .37.26 excluded by brief.
- Risk: menu priority is transient, by checkout path, shared by keyboard and pointer. No persistence, wire, public API, config or concurrency changes. No open findings.

## Final gate

`nice -n 19 env CARGO_BUILD_JOBS=4 RUST_TEST_THREADS=4 scripts/gate.sh` exited 0. Window tests: 272 passed, 0 failed. Final checks:

```text
advisories ok, bans ok, licenses ok, sources ok
lint floor ok (68 entries, 6 crates)
crates/docket-platform/tests/boundary.rs: OK
text guard ok (458 tests, 0 expectations)
Ran 10 tests in 0.277s
OK
```

Main checkout `docket check`: valid, existing stale Go warnings for docket-b1n and docket-dnc.42. No scratch terminals or desktop windows started; checked Hyprland, none mine. No remaining build work. Coordinator owns integration and publication.

## Try it

From `docket-badges`, reproduce with fictional data:

```sh
shots=$(mktemp -d)
nice -n 19 env CARGO_BUILD_JOBS=4 RUST_TEST_THREADS=4 DOCKET_PICKER_SHOTS="$shots" cargo test -p docket-window --locked project_badges
printf '%s\n' "$shots"/*.png
```

Open `1198-badges.png`: project-05 (3), project-06 (2), project-03 (1). Compare `658-badges.png` and `658-overflow.png`: project-05 stays, +2 more need you reveals project-06 then project-03. In the integrated native window, click a waiting shortcut to select it, or open overflow and press Enter to select the first hidden project. Native GPUI only; no browser preview, database, walkthrough or recording applies.
