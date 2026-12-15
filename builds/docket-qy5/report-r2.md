# docket-qy5 — Checkbox

Ready for coordinator verification. Each open local step has one checkbox, including collapsed and expanded multi-action cards. Click, Space and Enter share Done’s selection guard and `respond_step(id, None)` → `Action::Done(None)` owner write, receipt and failure handling. No toggle back or per-action state. The shortcut is inactive for that step during editing or saving. History keeps the noninteractive Done tick and colours only “Cannot do” red.

## Alignment follow-up

The new bounds assertion reproduced the compact mismatch (follow-up x=16 vs instruction x=48). A shared two-column heading now keeps wrapped instructions, follow-ups, links and errors in the plain text column. Rich heading details including the count and summary line up with the heading. Numbered actions and their Expect lines remain in the separate card body; plain records have no separate Expect field. The new bounds checks pass at both widths. Re-captured both after PNGs and compared all six button-row strips with the preceding captures: zero pixel differences.

Yes, the wording differs in the existing code: `crates/docket-window/src/steps.rs:351` says “Agent's next step:” and `crates/docket-window/src/steps/rich.rs:359` says “Agent next:”. Neither string changed.

## Try it

In `/home/rpmessner/dev/utils/docket-stepbox` run:

```sh
CARGO_BUILD_JOBS=3 RUST_TEST_THREADS=4 nice -n 19 cargo test -p docket-window --lib --locked step_checkbox
```

Expect two passing tests. They seed temporary repos, not the owner's store. For a hands-on check in a disposable repo with open steps, open Decisions → Your steps. Tab through the checkbox, Add result, Cannot do, Done, then the next checkbox. Rich buttons retain their existing Done-first order. Hover for a tinted fill, Tab for a blue ring. Space, Enter or click completes the whole step. Show done displays the tick; it cannot reopen the step.

Native GPUI, no browser checks. Preview unit, owner, URL, DB seeds, walkthrough JSON, recording and video: not applicable. No desktop window, scratch terminal or child session started.

## Evidence

Offscreen PNGs under `/home/rpmessner/dev/utils/docket/builds/docket-qy5/`:

- compact (658 logical px, 1316 × 2300): `evidence/compact/before.png` → `evidence/compact/after.png`
- wide (1198 logical px, 2396 × 2300): `evidence/wide/before.png` → `evidence/wide/after.png`

Same made-up steps at base 508aa15 and head eea1074. Four unique pixel signatures, distinct from all mockups, each below 9M pixels. The after files are the refreshed captures from the alignment commit. Set `DOCKET_STEP_SHOTS` to an empty absolute directory for the command above to reproduce after images.

### Differences from the approved panels

- Full app at 2× rather than a paired 1× illustration. Real project header, badges, current tab styling, footer, font rendering and empty space; no comparison headers or state legend. Compact shows Tickets/Decisions. Wide shows the split desk with Backlog on the left, a narrower Steps pane and overflow tabs; the reason wraps there.
- The weekly report is one line without the example ticket link. Live rows show agent follow-ups and the required Expect lines, so spacing and card heights differ. Two history entries dated by the fixture clock, Cannot do first, not three illustrative dates and entries. No welcome-email row.
- The visible 18px box sits in a 26px target including its focus ring, rather than the design note’s 24px target. Layout reserves 24px horizontally. Captures show rest; live headless pixel tests check hover and focus. Buttons also show a border on keyboard focus, per coordinator’s Tab-order requirement. No button moved or changed labels. The rich action count now starts under the heading text instead of at the card edge in the mockup, as requested in the alignment follow-up.

## Review against 508aa15d931425d90383f99c0d89056d6c23cc56

- Standards: fixed the first gate’s platform-boundary failure. `capture`/`capture_with_renderer` creates a fresh app and window, losing live hover/focus. With coordinator approval, extracted the existing readback into `docket_platform::headless_frame`, reused it in snapshot capture and the interactive test, documented in `docs/platform.md`. Protected boundary test unchanged. No new state machine or lint exemptions. No open findings.
- Spec: fixed compact keyboard entry (`view.rs`, coordinator-approved Go | Steps guard). Split already routed Tab via the divider and ticket pane; adding focusable controls made Steps reachable without changing split routing. Both widths check painted control states, Tab order and stored Done with no result. Also tested rich collapsed click, editing suppression, history colour and unchanged Go forward/reverse Tab and activation. Accessible role, unchecked state and name `Mark done: <instruction>` set on the checkbox. No open findings.
- Risk: existing owner write and receipt path unchanged. No persistence, wire, configuration or concurrency changes. New platform function is additive; boundary and 1×/2× offscreen tests passed. `machines/view/step_cards.rs` was inspected only: open remote cards show source/instruction, next action, links and applicable existing remote controls (including Done when permitted), no leading checkbox. No new remote action. Shared history gets the same red label and tick. No open findings.

## Verification

First red: missing checkbox; then compact Tab left the record Open. Focused steps suite 14 passed; Go keyboard, platform boundary and offscreen fixture passed. Final `CARGO_BUILD_JOBS=3 RUST_TEST_THREADS=4 nice -n 19 scripts/gate.sh` exited 0. Window: 438 passed, 0 failed. CLI fixture emitted missing evidence/recommendation warnings, not compiler warnings. Final output:

```text
advisories ok, bans ok, licenses ok, sources ok
lint floor ok (68 entries, 6 crates)
crates/docket-platform/tests/boundary.rs: OK
test tests::platform_names_stay_in_platform ... ok
text guard ok (788 tests, 0 expectations)
Ran 10 tests in 0.239s
OK
```

Full log: `/home/rpmessner/dev/utils/docket-stepbox/.pi/gate-aligned.log`. Main `docket check` valid, unrelated claimed/nothing-running warnings for docket-4bo.13 and docket-lqi.23. `git diff --check` clean. Worktree clean.

## Not verified

No live screen reader (headless GPUI returned no accessibility tree), native desktop interaction, live remote machine or real owner store. No work left for the build; publication and ticket close remain with the coordinator.

## Commits

`git merge origin/feat/docket-dnc.37.3-split-desk` reported already up to date before final captures. No merge commit needed.

- `1f8f8156fec61e20a5db9a99924bc11ab1b00bd1` — checkbox, Tab routing, history, spec and tests
- `fd8fd440d967439f888c8e9f7c4c3729c0e11dc7` — platform readback boundary and documentation
- `eea1074ec47ff9bb003c416560606b01b2cf9880` — aligned heading columns and regression bounds checks
