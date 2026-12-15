# docket-4kb.16 — Regrouped

Ready for coordinator verification. Clean `feat/docket-4kb.16-questions-regrouped`, merged through `758421511cfea3d3dd696118acd99117c276d9b7` (#235–240). Merge commit `6461a0b5db95adc6c1a07ed91431640e8798ef4d` matches the gated tree `c6f7a7786f3baf5172be0ab04e316eef8f4d01b4`.

- `daef575089afea1d0aa3947866c39b4c1ef131f1` — Questions, Answered, remote controls and input tests.
- `58960ecfa1ef7833b2dd0808f32420d00d065514` — design card, paging and column tests. No viewer tab edits.

Waiting choice and multi cards mark the matching row Recommended without selecting it. The multi check remains independent. A nonmatching suggestion gets its own wrapping line with a Recommended pill, as do confirm, text, design and answered suggestions when present. Offline and previous remote reviews retain their read-only option text. Send answer stays left; the two quieter buttons share a rail on the right and remain separate tab stops. Answered separates the recorded answer from the suggestion. Design picks fill their own columns; the recommended Pick is solid. The named pager keeps Shared Before alongside the options.

## Evidence

Captured: 758421511cfea3d3dd696118acd99117c276d9b7 → 6461a0b5db95adc6c1a07ed91431640e8798ef4d

Whole-window 1× GPUI offscreen captures in `builds/docket-4kb.16/evidence/` in the main checkout. Same synthetic album questions, ticket, kit data and charts on both sides, temporary test fixture only. IDs generated per run. Replaced all ten PNGs using `Request::Shot` with the `server.rs:22` capture_motion guard. The earlier direct `shot()` bypassed the guard and painted keyboard focus on the divider. Visually checked all six 1198 renders, including the extra baseline Answered. The entire eight-pixel gap (x=775–782) is dark #101019 between the panels; no blue pixels in that strip in any render. Verified each delivered file matches the guarded output. Suggested regression check for the shared capture helper: assert that strip stays dark for a split Answered capture, rejecting the unguarded bright bar. No product changes for this correction.

- `question-658/{before,after,after-answered}.png` — 658×1160 waiting, 658×660 answered.
- `question-1198/{before,after,after-answered}.png` — 1198×1257 waiting, 1198×767 answered.
- `design-review-658/{before,after}.png` — 658×800.
- `design-review-1198/{before,after}.png` — 1198×865.

### Differences from the picked pictures

- All: inset panel frames, borders and footer from #235 change margins, content widths and wrapping. Fixture uses alpha alone (no beta chip), docket-q instead of alpha-q IDs, different generated IDs, dates and counters (including two steps). The 1198 left pane shows the epic overview rather than task lanes; the divider and focus outlines differ. Tab overflow and metadata line breaks move accordingly.
- Waiting: the second editor is empty instead of showing the mock draft (offscreen snapshots omit drafts). At 1198 the compact title ellipsis falls earlier. Option wraps, card heights and gaps differ slightly. Answered: date/time, line breaks, evidence and answer spacing, and space below the card differ.
- Design: coordinator-approved fixture copy only: “Compare Wind speed and Waves for the twelve hours after sunrise at North Pier.” Core requires both change names verbatim. The 658 viewport is 40 px taller to clear the framed footer. Metadata wraps onto additional lines, and preview widths and header spacing shift. Still three visible options at 658, two plus pager at 1198.

## Reviews

Compared against `3bc6d6b97ec2b226d39d84adce152c8cbb89ff7c` including integration history; isolated this ticket's 11 files against `7584215`. Reviewed in this session. No open Critical or Important findings.

- Standards: extracted evidence, reply, review body, legacy tiles and grid retry helpers to satisfy lint limits. No new state machine, lint exceptions, dependencies or protected changes. `git diff --check` clean.
- Spec: fixed a compact-title press moving Accept before release (`questions/cards.rs`, answer_controls), failed legacy pictures pushing Not now under the footer (40 px compact tiles), and a four-file list moving the last context-menu target behind the footer (compact vertical spacing for multiple files). Red tests first showed the separate recommendation and inset Pick. Tests now measure title, ticket and four 160-character options at minimum split, 658 and 1198, exercise check order, written answers, Accept, evidence request, set-aside, keyboard and simultaneous grid columns through paging. Existing remote, retry, resend, answered, menu and selection checks pass.
- Risk: level 4, headless UI actions read back from the scratch question store. `regrouped_options`, `regrouped_keyboard`, `regrouped_fallback_and_actions`, `grid_columns`, `narrow_grid_keeps_before_beside_each_option`, `failed_option_has_no_pick_until_retry`, `far_answers`, `resend_uses_new_coordinator` and `menu_pairs_at_both_widths` all passed. Rendering still feeds the existing response and checked-design paths. No record, wire, public API, shared configuration or concurrency changes in this ticket.
- UX critique: composition (balance, whitespace, rhythm, grouping) passes for the pictured cards. No cut controls there. The narrow three-change stress case needs scrolling to reach Pick; tested after scrolling. Affordance: evidence is underlined, secondary actions are visibly paired, and the solid Pick aligns with Bars. Minor discoverability tradeoff: Area is off-page in the split; count and named Next option expose it. No further change beyond the pick. Brand lens skipped (no brand guide).

## Verification

`CARGO_BUILD_JOBS=2 RUST_TEST_THREADS=2 nice -n 19 scripts/gate.sh` exited **0** again after the guarded recapture. Full log in worktree `.pi/758-gate.log`.

```text
test result: ok. 530 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 155.49s
advisories ok, bans ok, licenses ok, sources ok
lint floor ok (68 entries, 6 crates)
text guard ok (908 tests, 0 expectations)
Ran 10 tests in 0.257s
OK
```

Main checkout `docket check`: valid, no errors; unrelated stale record and proposal/Go warnings. No child terminals or live windows started. No push, PR or ticket close.

## Try it

Open the four evidence folders above and compare before/after. In the coordinator's installed build, open Decisions → Questions on a scratch choice: look for a single outlined recommendation. Tab from the editor through Send answer, Ask for more evidence and Not now. On a scratch multi, mark two options and send; open Answered to compare the recorded choices with the suggestion. In Review options, narrow the split and page right: Before stays visible, each Pick stays below its previews. Use only disposable questions to try sending or picking.

Repeatable headless check from `docket-regrouped`: `CARGO_BUILD_JOBS=2 RUST_TEST_THREADS=2 nice -n 19 cargo test -p docket-window --locked -- regrouped_ grid_columns narrow_grid`.

## Not verified / remaining

No live desktop, real remote machine, native screen reader or other platform check. No browser app, preview unit, URL, preview database, walkthrough JSON or video applies. No product work outstanding from this review. Coordinator owns publication, install and owner trial.
