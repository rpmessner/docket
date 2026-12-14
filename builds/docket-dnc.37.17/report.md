# docket-dnc.37.17 — design choice only

**Recommend B, the Answered tab.** At 900px high it showed 17–18 complete decisions instead of 7–8, without changing how you answer open questions. The fourth tab fits even in the default 1198px split. A is better if you often check what happened on a particular day while working through the queue.

Captures beside this report in `/home/rpmessner/dev/utils/docket/builds/docket-dnc.37.17/`:

- A · [Timeline 658](ans-timeline-658.png) / [1198](ans-timeline-1198.png). Waiting titles first, then UTC day sections with time, title, reply and ticket. No tab switching; an extra click to read or answer an open question. Day headers consume a row each.
- B · [Answered tab 658](ans-tab-658.png) / [1198](ans-tab-1198.png). Questions keeps the open cards. Answered (72) uses the entire pane for date (MM-DD), kind when space allows, title, reply and ticket. Costs a tab switch. The prototype starts on Answered for the comparison; production should start on Questions.

Both start on No merges (24); Merge shows approvals alone, All includes them. Search covers title, ask, answer and ticket or PR reference. Pull-only questions show PR number instead of inventing a ticket. A row opens the existing full question, evidence, recommendation and answer; **Change answer** at the bottom is Reopen. Back to list returns. Empty: “No answers yet. Questions you answer will appear here.” No match: “No matching answers. Clear the search or choose All.” At 500 answers both filter and sort in memory and use GPUI uniform_list to lay out only a requested range of 36px rows. Not benchmarked.

## Render critique

- B, major density/typography: in the 419px split pane, kind labels squeezed even short titles into ellipses. Hid that column below 500px in split; kind filters stay. Long replies still truncate; read in full on open.
- Both, major colour/affordance: the search outline was about 1.8:1 on the default background. Added a muted outline (~9.3:1). Active filters have an underline and count. Whole rows have a chevron and hover state; no urgency colours on history.
- A, minor hierarchy/composition: date labels blended into rows, then looked like buttons with a tight fill. Made them full-width neutral bands. Waiting still comes first. B's aligned columns and active-tab hierarchy had no additional issues. No brand guide found.
- Open: A sacrifices direct answering; B's compact dates omit year until opened. Both use the app's small table type. Round two needs navigation and scroll restoration, keyboard and interaction checks, non-answer states and reopen routing. Only the populated list renders were exercised, not clicks, search results, empty states or 500 records.

## Draft owner question — not filed

Kind: choice · Title: Where should answered questions live?

Ask: Compare the same three open questions and 72 answers in the four captures. Would you rather see past decisions grouped by day below compact waiting titles, or keep the open cards and give history its own searchable tab? Both hide merge approvals until you ask for them.

- Timeline in Questions
- Separate Answered tab

Recommend: **Separate Answered tab** — more than twice as many decisions visible and no extra click to answer an open question.

## Evidence

Branch `feat/docket-dnc.37.17-answered-history`, clean; no publication.

- `433f2d7816c1c2c719e618e91ebae7166d1aaf0e` ticket
- `d700a8adbdb1356ff0511465e8fff2f8de94a3ee` `python3 crates/docket-window/fixtures/answered_fixture.py` creates a scratch root with isolated config, runtime, state and recording hc. 48 merge approvals and 24 choices, confirms and written answers across 23 days, plus three open.
- `2bfc541d03f57a86aaf62e2d8352f2b3d5b60574` `DOCKET_ANSWERS=timeline` or `tab` on the real Questions view. Temporary; remove the switch and losing variant in round two.

Inspected all four final `ui shot` PNGs. Scratch workspace 15 silent, isolated XDG paths, PID checked before driving. No scratch window left (only PID 785942, different runtime). An earlier manual scratch CLI answer probe inherited the real coordinator config and sent a synthetic notice to t1; reported immediately. The generator writes synthetic records directly. Windows and tests used a recording hc stand-in. For the gate the stand-in needed `ls --json` to return `{"terminals":[]}`; failed or malformed replies caused the discovery test to fail on a warning. No test or guard changes.

`docket check` valid, pre-existing stale Go warning on docket-b1n. `scripts/gate.sh` switch unset, exit 0. Tail:

```text
test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.03s

text guard ok (316 tests, 0 expectations)
..........
----------------------------------------------------------------------
Ran 10 tests in 0.280s

OK
```
