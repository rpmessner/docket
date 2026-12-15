# docket-2jf — approved callout committed, final gate passed

Branch `feat/docket-2jf-design-dispatch` at `e765cb241d3c88501d5f253831b27bb976b7f7e7`, `/home/rpmessner/dev/utils/docket-designdispatch`. All code committed. Only the pre-existing untracked `tickets/docket-2jf.md` remains, untouched. No push, PR, ticket closure, live owner interaction or scratch terminals. Publication belongs to t1fx. Depends on PR 182: verified `a5a5a36` and Mac fixes `28696d2` are both ancestors.

## Summary and evidence for publication

Design: docket-2jf docket-q-224e0692db2569a5 e5b4c5b573eea3f99b2ddc2224bf9100aa7fe2d493df477134bd9764027819c4 Tinted callout

Visual change: docket-2jf/narrow — At 658 px, Work approvals shows who acts next in a tinted callout. Open question focuses the pending design without answering.

Visual change: docket-2jf/wide — At 1198 px, the right pane shows the same callouts for missing mockups and a pending choice.

Change | Before | After
---|---|---
docket-2jf/narrow | ![Before at 658](evidence/narrow/narrow-before.png) | ![After at 658](evidence/narrow/narrow-after.png)
docket-2jf/wide | ![Before at 1198](evidence/wide/wide-before.png) | ![After at 1198](evidence/wide/wide-after.png)

Paths relative to `/home/rpmessner/dev/utils/docket/builds/docket-2jf/`. Use the new evidence files for immutable PR URLs. Before: real offscreen Herdr-look baseline without dispatch changes to the window (1f047d5 look; a5a5a36 adds records and Mac tests). After: rendered again at final HEAD. All four 2× crops compared with `design/v2/callout-{before,after}-{658,1198}.png` using ImageMagick AE: **0 changed pixels each**. The first grey proposals were too alike; v2 compared separate pill and tinted treatments at card scale. Owner selection relayed by t1fx.

## Commits

- `1aeefc0` pure replayed design verdict and named core tests after fast-forward to `8dc1f5a` (#179). The initial hook refusal for missing blocker docket-kln cleared with that coordinator-approved merge.
- `7eb20c8` merge Herdr look; `ac93f41` pickup, CLI and stalled slot ranking; `b5e65cd` approved callout, question link, wake and Board protection.
- `c2bd0f9` Mac-test branch merge; `d6e09f5` remerge latest Herdr look; `e765cb2` rustfmt click-handler layout after initial gate stopped at formatting.

## Dispatch contract and evidence

Only the exact ticket label counts. Fresh shared questions must replay and validate, then the chain tail must have a pictured owner pick. A build or hold wins; design precedes other asks and slot waits. Plain ready **omits** blocked designs from JSON and separately prints `Not ready: ID needs design approval (reason)` in a terminal. The spec supersedes the Goal wording, confirmed by t1fx.

`ready --go --json` retains otherwise eligible rows with these fields:

```json
{"pickup":"needs_design","why":"missing","pulls_checked":false}
{"pickup":"needs_design","why":"incomplete","pulls_checked":false}
{"pickup":"needs_design","why":"pending","pulls_checked":false}
{"pickup":"needs_design","why":"not_approved","pulls_checked":false}
```

No such row in `--unclaimed` or `capacity.next`. One missing proposal with one free sibling gives `"excluded":{"held":0,"needs_design":1,"waiting_on_you":0,"waiting_for_slot":0,"building":0}`. Unknown exclusions stay null; slot reasons unchanged. Corrupt history fails the command.

- Named core tests cover all six observations. Before wiring, the scratch CLI returned both children rather than only the sibling. The two design contracts in `crates/docket-cli/tests/commands.py` passed with temporary HOME: exact PTY text, hold precedence, epic Go, linked worktree owner pick, last slot in both queues, set aside, evidence, text, Neither, reopen, supersession, withdrawal and corrupt history. Open design is `asked`, missing is `stalled`, free sibling not slot-blocked.
- Recording hc reproduced erroneous normal and catch-up sends. All three `input_tests::wake::design_` tests passed again at HEAD: zero sends while blocked, one on the second read after approval, both widths with correct question navigation and no answer, unchanged stopped Board text.
- Main read-only snapshot 2026-12-15 04:10 UTC (`docket ls --json` and this worktree's binary `ready --go --json`): docket-u7y `needs_design/missing`; docket-q90 and docket-vbl `held` without why; docket-1cb, docket-2jf and docket-yye in progress, absent from this queue. No verdict inferred from absence. Recheck before rollout; no migration or decisions performed.

## Review against e31e288efb813ae640f9b585056655d7ca52ac25

Reviewed in session without delegation; isolated build changes against `a5a5a36` after merges (15 files). No open Critical or Important findings in this slice.

- **Standards:** extracted queue and omission helpers, removed styling based on string prefixes, fixed Clippy and formatting. Existing question FSM and pickup table, no lifecycle, protected-config or persistence changes.
- **Spec:** fixed independent slot ranking in `stalled.rs` and the Stalled section hiding design waits. Per coordinator, `SetAside` remains pending for dispatch but is not an open ask for stalled, so can appear stalled, as can refusal. Follow-up: decide whether set-aside questions of all kinds should count as asked. No new accounted kind.
- **Risk:** reproduced unintended Board label leakage, preserved the existing stopped-turn display via a no-design path and verified exact rendered text with cleared targets. Earlier `go-state.py` fixture exited 1 on `needs_design`; t1fx routed it. Final read-only inspection now finds explicit support in both go-state and launch. External suite not run. Pickup is a snapshot, not a launch reservation.

Overlaps: CLI output/catalog/skill/commands.py with ticket writes; core question/design.rs and window input_tests/design.rs with #179; Board, go/view.rs, go/pickup.rs and wake fixtures with the Herdr look and Mac tests. No direct viewer, remote, pull card or ticket-write implementation changes.

## Try it

Open `design.html` beside this report or the four evidence files. In this checkout run `nice -n 19 env CARGO_BUILD_JOBS=4 RUST_TEST_THREADS=4 cargo test --locked -p docket-window --lib input_tests::wake::design_`. Set DOCKET_PICKUP_SHOTS to an empty directory for fresh PNGs. CLI: `python3 crates/docket-cli/tests/commands.py "$PWD/target/debug/docket" -k design` after building the debug binary. Native offscreen fixtures only per brief; no server, preview owner/unit, DB, seed, walkthrough or recording.

## Final gate

`nice -n 19 env CARGO_BUILD_JOBS=4 RUST_TEST_THREADS=4 scripts/gate.sh` exited **0** at `e765cb2`. Full output: `gate-final.log` beside this report. Window 347 passed, core lib 67 passed. `git diff --check` clean; main `docket check` valid, zero errors and 31 warnings. No further code work pending.

```text
advisories ok, bans ok, licenses ok, sources ok
lint floor ok (68 entries, 6 crates)
crates/docket-platform/tests/boundary.rs: OK
test tests::platform_names_stay_in_platform ... ok
text guard ok (637 tests, 0 expectations)
Ran 10 tests in 0.371s
OK
```
