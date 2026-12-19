# docket-4kb.7 — Decisions card titles (design round)

**Recommend wrap.** The entire question stays visible before you answer. Two-lines saves 96 px in the narrow split and 24 px at 658, but hides the end of the question until you click the card. No product change, preview or live window.

## UI and evidence order

Folder: `~/dev/utils/docket-cardtitle/.pi/design/docket-4kb.7/`. Both options use the existing theme, title type and Lucide checkmark. The check stays on line one. The images are whole offscreen GPUI windows, not composites. The four local PNG blob IDs match the coordinator’s pinned commit. `today-narrow.png` and `today-658.png` are local baselines only.

### wrap → question-narrow, question-658

Full 160-character title: six lines at minimum split, three at 658.

Image: https://github.com/rpmessner/docket/blob/1e60341f3a042c2b51db559fab32fe8e99ddef74/docket-4kb.7/question-narrow/wrap-narrow.png?raw=true
Image: https://github.com/rpmessner/docket/blob/1e60341f3a042c2b51db559fab32fe8e99ddef74/docket-4kb.7/question-658/wrap-658.png?raw=true

### two-lines → question-narrow, question-658

Two lines and an ellipsis. Clicking the card body revealed the same full title at both widths in the input test.

Image: https://github.com/rpmessner/docket/blob/1e60341f3a042c2b51db559fab32fe8e99ddef74/docket-4kb.7/question-narrow/two-lines-narrow.png?raw=true
Image: https://github.com/rpmessner/docket/blob/1e60341f3a042c2b51db559fab32fe8e99ddef74/docket-4kb.7/question-658/two-lines-658.png?raw=true

## Measurements

`cargo test -p docket-window --locked decision_card_titles` traced 120-character titles across five window layouts. Before the prototype, open and answered question cards and collapsed and expanded pull requests failed at the minimum split (300 px including the divider), 658 px pane, standalone 658 window and default 1198 window. Steps and work approvals fit throughout. All six fit a 1198 px pane. Total: 16/30 failed before, 30/30 fit under wrap. The ordinary question and pull icon rows let the text keep its single-line width. Design questions already constrain their title. A shrinkable text column with normal wrapping keeps the icon outside the text.

`DOCKET_TITLE_VIEW=today|wrap|two-lines` (one value per run) with `cargo test -p docket-window --locked title_pictures`: all three runs reproduced their PNGs byte for byte. The fixture includes 30 tasks under six epics, a 90-character epic name and docket-dnc.37.17. Inspected all six at full size. The proposed titles end 18 px inside the card by layout, with 12 px before the ask. Pixel scan: rightmost title ink at x=1058 vs card edge 1083 narrow and x=617 vs 641 at 658 for both options. No overlap, cut glyphs or popovers in the proposals. Only the baselines reproduce the title cut.

## UX critique

- Typography and composition: fixed the edge cut and aligned continuation lines with the first word (Law of Continuity). Adjusted fixture height to end the list between rows. Title contrast 10.17:1 on the sampled card surface. No new colour or hierarchy issues; Accept remains the primary action.
- Density and affordance: two-lines hides part of the decision with no explicit opening cue beyond the ellipsis. Prefer wrap rather than add controls. No new empty, loading, partial or error states or copy. Existing open and answered states only. Brand lens skipped: no mood, voice or tokens document.
- Separate issue: a long recommendation also overflows the narrow card. Reported to coordinator; used a short recommendation in all pictures without changing its renderer or any actions.

## Data
Skipped: no table or column changes.
## State
Skipped: no state table or new event. The compact mockup reads existing card engagement.
## Flows
Skipped: no data or state changes.

## Review against e8a700d4fa678c1c11b7b86f750b441e4fdb7342

### Standards
Fixed disallowed fixture writes and lint warnings; reused the title icon mapping. No open critical or important findings.

### Spec
Both requested options and widths are present. Only wrap meets the ticket’s full-title requirement without opening the card. The second option is a design alternative, not a completed implementation. No other card content changed. Pending: owner choice and real build.

### Risk
No persistence, wire, public API, shared config or concurrency changes. The prototype runs in the test renderer only. No child terminals or scratch windows opened.

## Handoff

Keep **both** test commits `0d709d46eacf5351c4f871d51aac157580edb67a` and `3f828f17854b7cab2148adf9c06ba48193a1ec4d` in order for the real build. The second brings the measuring fixture within the lint floor. Discard prototype `f71dcd2aa53b6fe9572d53264c17b1870b4cc0bf`. Do not merge the branch.

## Gate

`nice -n 19 env CARGO_BUILD_JOBS=2 RUST_TEST_THREADS=2 scripts/gate.sh` exited 0. Format and Clippy passed. Rust summaries: 805 passed including the repeated platform boundary check, 0 failed, 0 ignored; 463 window tests. CLI fixtures printed missing evidence/recommendation warnings. `docket check` in main: valid, no errors; unrelated claimed-ticket warnings for docket-4bo.13 and docket-4kb.6. Worktree clean.

```text
advisories ok, bans ok, licenses ok, sources ok
lint floor ok (68 entries, 6 crates)
text guard ok (813 tests, 0 expectations)
Ran 10 tests in 0.442s
OK
```
