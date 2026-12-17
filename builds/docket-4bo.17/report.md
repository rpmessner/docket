# docket-4bo.17 — Far pull outcomes

`feat/docket-4bo.17-far-outcomes` at `f3904f1ae25cc7a3ef726cf881be9aa8940eb180`. Clean worktree. No push, PR, installation, live-machine trial or ticket change. No scratch terminals or windows launched.

## What changed

Each far snapshot adds a separate, optional section for the 50 most recently updated closed or merged GitHub pulls. The window baselines the first successful read per machine, store and project, including after disconnect. Later closures are identified by URL and closure time. The desktop alert names the machine and includes the URL, subject to both notification settings. The open pull list and ready settlement are unchanged.

`remote notify` takes `merged` or `closed` with the URL. The far side checks the configured project, origin, GitHub state, closure time, head and live route before a guarded paste. It uses the initiative resolver and excludes the repo merger when scoped. No merge operation. The existing durable ID book handles duplicate commands. Only a proven preflight change reopens delivery; a lost reply may be looked up but never triggers a second paste.

## Evidence

The first fake-machine merged test failed on the missing snapshot URL before implementation. The final remote suite passed all 24 tests, including one guarded merged paste with the URL across replay, changed GitHub result followed by closed, an initiative route change, and an uncertain paste with duplicate lookup. Window tests passed for reconnect (including a new closure while away), changed review without a second alert, and uncertain delivery without retry.

`nice -n 19 env CARGO_BUILD_JOBS=3 RUST_TEST_THREADS=3 scripts/gate.sh` exited 0 (`.pi/gate6.log`, 615 window tests). Final output:

```text
advisories ok, bans ok, licenses ok, sources ok
lint floor ok (68 entries, 6 crates)
crates/docket-platform/tests/boundary.rs: OK
text guard ok (1033 tests, 0 expectations)
Ran 10 tests ... OK
Ran 20 tests ... OK
```

Main-checkout `docket check` valid, zero errors, unrelated claimed-ticket warnings. `git diff --check` clean.

## Review notes

Reviewed against `ce55984ce362691a0f1a5d536718399997d6301d` in this session.

- Standards: moved GitHub command construction into forge after the boundary test caught host details outside it. Replaced dropped errors and untyped test JSON, and put the notice lifecycle and retry guard in a docket-fsm table. No lint exceptions.
- Spec: separated one-time alerts from delivery so a changed preflight cannot duplicate an alert. Followed the brief’s fresh reconnect baseline for outcomes over R13b’s older wording. No changes to ready reconnect handling.
- Risk: tightened project validation to exact configured paths rather than any related worktree. Fake-machine replay, changed route and uncertain-send tests exercise the actual command and receipt store. Optional snapshot fields allow older senders to omit outcomes. No new persistent format. No outstanding Critical or Important findings.

## Remaining verification

No live GitHub, network, work_mac or desktop-daemon check. Polling is bounded: an outcome that falls outside the latest 50 updated closed pulls before observation can be missed. The time cutoff assumes a reasonably synchronized far clock. The extra GitHub read adds latency and API usage.

A work_mac check would need matching builds, a connected machine with authenticated gh, a configured disposable project and live coordinator, notifications enabled on both sides, and two throwaway pulls. After a successful baseline, merge one externally and close the other without merging. Expect one corresponding URL paste each and local alerts naming work_mac. Disconnect and reconnect; neither should repeat. No owner trial requested.
