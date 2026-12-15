# docket-4kb.7 — Two lines

Ordinary open questions and collapsed pull requests now show up to two lines with an ellipsis when needed. Click the question body or expand the pull to read the full title. Answered question details show it in full. A recommendation had the same unconstrained flex child beside its badge, so it follows the same rule. No button or action changes. Steps and work approvals already fit; their renderers are unchanged.

## Evidence

Captured: 7f8413e5b1b02374f39e535c524f86781cb5ea55 c8bbca581da5d0f81803e9fc61800e09923a3769

Whole-window offscreen captures in the main checkout, same synthetic Crossrail data, theme and scale on each side:

- `builds/docket-4kb.7/evidence/question-narrow/{before,after}.png` — 1100 × 886, minimum Decisions pane.
- `builds/docket-4kb.7/evidence/question-658/{before,after}.png` — 658 × 680, standalone Decisions.

Differences from the pick: none. Both after PNGs match their two-lines originals byte for byte. The temporary design-round capture fixture was rerun against the final renderer, not committed. Typography review: major edge cut before, resolved at both widths. Scale and weight unchanged, continuation aligned under the first word, 18 px right inset and 12 px before the ask. No new readability, consistency or type-token issues. The ellipsis remains the only cue to open the card. Brand review skipped (no brand guide).

Before: `decision_card_titles` failed 16/30 measurements for 120 characters: open and answered questions and collapsed and expanded pulls. After: the test passes for 120 and 160 characters with docket-dnc.37.17 at minimum split, 658 and 1198 panes, standalone 658 and default 1198 windows. It checks rendered text, glyph positions in each title cell, two-line limits, narrow ellipses, separation from the ask/metadata and full text after opening. Step creation caps instructions at 120, so only the extra 160-character step is synthetic in memory. Captured question opened from 48 to 144 px narrow and 48 to 72 px at 658.

## Review against 7f8413e5b1b02374f39e535c524f86781cb5ea55

- Standards: fixed function length and test arithmetic lint findings. Existing engagement and expansion state only. No suppressions or shared configuration changes.
- Spec: fixed the measurement to distinguish clipped text in the neighbouring ticket pane from the same title in Decisions. Checked all four failing card states and both previously passing types. No open Critical or Important findings.
- Risk: local layout only, no persistence, wire, public API or concurrency changes. Input test opens, accepts, reopens the answer and expands a pull; `test input_tests::card_titles::decision_card_titles ... ok`. Existing design title behavior retained. Reversible by reverting the branch changes.

## Verification

`git merge origin/feat/docket-dnc.37.3-split-desk`: already up to date. `CARGO_BUILD_JOBS=2 RUST_TEST_THREADS=2 nice -n 19 scripts/gate.sh`: exit 0. CLI fixture emitted missing evidence/recommendation warnings, not compiler warnings.

```text
test result: ok. 463 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 87.43s
advisories ok, bans ok, licenses ok, sources ok
lint floor ok (68 entries, 6 crates)
crates/docket-platform/tests/boundary.rs: OK
text guard ok (813 tests, 0 expectations)
Ran 10 tests in 0.237s
OK
```

`git diff --check` clean. Main checkout `docket check` valid with unrelated claimed-ticket warnings. Clean branch feat/docket-4kb.7-title-two-lines, commits af6ee74859e91d9bc46b20968b181461965b89e5, d3a0070ba0fe36b1c798921ac152e112aed5fc9a, c8bbca581da5d0f81803e9fc61800e09923a3769. No child terminals or desktop windows opened. Publication and ticket close remain with coordinator.

## Try it

In the built desktop app, open Decisions → Questions and narrow the pane with a long question visible. Look for two lines ending in …, then click the ask text. The full title should appear above the ask. Expand a long pull request to check the same behavior. To reproduce offscreen from this branch: `CARGO_BUILD_JOBS=2 RUST_TEST_THREADS=2 nice -n 19 cargo test -p docket-window --locked decision_card_titles`.

## Not verified

No live desktop or owner-data check. Native GPUI, no browser checks: preview unit, owner, URL, database seed, walkthrough JSON, recording and video not applicable.
