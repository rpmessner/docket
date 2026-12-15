# docket-dnc.37.26 — All projects in both panes

Branch `feat/docket-dnc.37.26-all-projects-both-panes`, commits `7ffab36`, `f13b436` (integration through `dc7dd18`), `a39b9b3`. Not pushed. No tracked changes left. The two pre-existing untracked ticket files were not touched.

`Shell::ticket_repos` returns readable checkouts in picker order, or just the selected repository. The existing scope machine parks and restores the ticket finder alongside decisions. Ticket and decision targets use independent checkout paths. Each finder keeps its own layout: Board mixes lanes and tiles, List virtualizes section headers with rows, Timeline uses the longest date range across groups, Backlog shares one scroll, and Graph opens grouped epic tiles. Decision 44 updated.

## Evidence

- Red: the original rendered List had no alpha section. See `before/658-Board.png` and `before/658-List.png` beside this report. Final GPUI captures: `verified/` contains all five views at 658 and 1198 with three scratch projects. Use `verified/`, not the intermediate captures.
- `grouped_finders` checks section order, scrolling to the third List group, Graph drill-down, Back/Forward and restoring gamma's saved Board at both widths. `grouped_board_mixes_lanes_and_epic_tiles` checks the three-epic threshold and return. Two write tests verify alpha's Go mark from Backlog and from the Board reader after history travel, while gamma remains the picker project.
- `docket check` valid; existing stale marks on docket-b1n and docket-dnc.42. No scratch desktop windows or Herdr terminals started. All screenshots are headless; the existing Docket client was not used.

## Review against adba5099008060403afbdafd38f49d23fab1415a

- Standards: reused Park/Restore rather than adding scope flags per finder. Extracted lane and list headings to stay below the lint limit. No open critical or important findings.
- Spec: fixed restoration of a foreign ticket through history, kept project filters separate, and preserved access to ticket views when entering from a pull-only checkout. Composition review found short List heading backgrounds and Timeline headings blending into rows; made section bars full width with stronger labels and a divider. Rechecked captures. No single-project fallback.
- Risk: fixed selected-index lookups in ticket writes, graph batches, evidence and question links. Triaging and undo keep checkout paths, and history validates ticket and decision destinations separately. No wire, config or storage format change. Tests cover owner writes in scratch repos, not a live desktop session. Large-project performance was not benchmarked.

## Final gate

`nice -n 19 env CARGO_BUILD_JOBS=4 RUST_TEST_THREADS=4 scripts/gate.sh` exited 0. Full output: `gate.log` beside this report.

```text
test result: ok. 290 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 14.55s
advisories ok, bans ok, licenses ok, sources ok
test tests::platform_names_stay_in_platform ... ok
text guard ok (476 tests, 0 expectations)
Ran 10 tests in 0.263s
OK
```

## Try it

After the coordinator installs the build, choose a project and open List. Choose **All projects**, then **Tickets** if narrow. Scroll Board, List, Timeline and Backlog: each nonempty project has a heading and count. Timeline shares one scale. **Graph starts on tiles only in All projects**. Pick an epic, then use Epic map to return. Choose the original project and check that List returns.

To reproduce without installing, from the build checkout run `nice -n 19 env CARGO_BUILD_JOBS=4 RUST_TEST_THREADS=4 DOCKET_PICKER_SHOTS="$(mktemp -d)" cargo test -p docket-window --locked grouped_`. The tests seed temporary Git repositories. Native GPUI; no browser preview, server, database, walkthrough or video applies. Remaining: coordinator publication, owner try-out and ticket close-out.
