# docket-dnc.37.17 · Round 2: Answered tab

Implemented B, chosen in `docket-q-69e2c2b49ea2d6da`. Branch `feat/docket-dnc.37.17-answered-history` is clean. No push, PR, merge or ticket change.

- `e5fa9150d3fbeacf7a6011f9b250b207ae2b11d4` — window, history and rendered tests. Removed the switch and timeline prototype. Kept `crates/docket-window/fixtures/answered_fixture.py`.
- `985b492c2e0c6e49bf19ce7f7257a5ef11cc502e` — `README.md` and `docs/specs/docket.md`.

## Try it

Decisions starts on Questions. Open **Answered (72)** on the Atlas fixture. **No merges (24)** hides 48 approvals. Press `/`, type `route` and expect three matches. Open **Route colours** to see the full question, evidence and reply. **Back to list** returns to the same search and position. Escape clears the text. **Merge** or **All** includes approvals; search by PR number. **Change answer** reopens a question in Questions (test this only on scratch data).

## Captures

Actual GPUI window rendered headlessly at 1× from the Atlas scratch fixture. All ten PNGs are beside this report and were visually inspected.

| State | 658 × 900 | 1198 × 900 |
|---|---|---|
| List | [658](ans-final-list-658.png) | [1198](ans-final-list-1198.png) |
| Search | [658](ans-final-search-658.png) | [1198](ans-final-search-1198.png) |
| No match | [658](ans-final-no-match-658.png) | [1198](ans-final-no-match-1198.png) |
| Empty | [658](ans-final-empty-658.png) | [1198](ans-final-empty-1198.png) |
| Opened | [658](ans-final-opened-658.png) | [1198](ans-final-opened-1198.png) |

## Critique and fixes

- Density and composition: the 1198 split gives Decisions about 419px. Dropping kind there and tightening the reference column keeps the fixture titles readable. Kind remains a filter. Long replies still truncate by design; opening the row shows the full text. Dates share one column width even when years differ.
- Hierarchy and colour: plain parenthesized totals, no urgency marks on history. The selected filter has an underline and result count. Search outline and metadata use the muted theme colour (~9:1 against the default background). No further colour or hierarchy issue seen.
- Typography and affordance: aligned compact dates and references, full-width row targets, chevrons and a visible `/` hint. Empty copy explains where answers come from; no-match copy points to clearing the query or All. In testing, a fresh receipt initially hid Change answer. Opening a row now ends that receipt immediately. No project brand guide to apply.

## Evidence

- `DOCKET_ANSWER_SHOTS=<scratch root> cargo test -p docket-window --locked answered`: six passed, including capture generation. Inputs use real GPUI hitboxes and the editor's native text-input path. Clicks cover filters, search, opening a row, Back, Change answer and re-answering. Verified title, ask, reply, ticket, PR number, `/`, Escape, and that filters and typing add no visits. A local New Year boundary test checks both day and year.
- With 500 answers, the rendered test checks a bounded visible row set, scrolls by 1453px, and verifies the same row bounds after model reload, Back to list and history back/forward through both the detail and tab. No timing benchmark claimed.
- `scripts/gate.sh` exited 0, including 190 window tests, no lint exceptions. `docket check` valid; existing warning about the stale Go mark on docket-b1n. `git diff --check` clean against base. Scratch XDG dirs and a recording `hc` stub for tests, with `ls --json` returning an empty terminal listing. No live owner UI driven. No scratch windows remain.

Gate tail:

```text
test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.03s

text guard ok (322 tests, 0 expectations)
..........
----------------------------------------------------------------------
Ran 10 tests in 0.269s

OK
```
