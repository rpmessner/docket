# Report: docket-u0h (design round: mockups only)

## What changed

- Throwaway `#[cfg(test)]` mockup harness on `design/docket-u0h-research-review`: `crates/docket-window/src/research_mockup.rs` (+ `research_mockup/live-delays.txt`, the made-up note) and the capture test `input_tests/research_review.rs`. There are test-only hooks in `board.rs`, `drawer.rs`, `lib.rs` (a `research` scene field on `Shell`), `shot.rs`, `questions/cards.rs` and `view/panes.rs`. None of this is meant to be merged, and the non-test build is unchanged.
- 23 whole-window `Request::Shot` captures, drawn by the window's real code in the headless GPUI test app with temp XDG dirs and no display (`WAYLAND_DISPLAY` unset). They cover 1198 and 658, dark and light. The data is made up: project `harbour`, research ticket `harbour-7`, a 55-line note and 2 owner comments.
- Design pack: `~/dev/utils/docket/builds/docket-u0h/evidence/design-pack.md`. It covers:
  - Data: the proposed `status: review`, `kind: research`, `derived_from`/`cites`, and question kind `review` with comments.
  - State: the status machine as it is now (generated from `status::mermaid()`) and the proposed one.
  - A TLC-checked review-flow statechart. All 4 rules hold, plus no deadlock. Files are in `evidence/statechart/`.
  - Three flows, including the refused follow-up path.
  - UI: the options, a copy table for each state, and the ux-critique findings.
- CLI refusal mockup, shared by all options: `evidence/cli-refusal.txt` and `evidence/cli-refusal.png`. It shows `new --derived-from`, a gap `question new` and `doc path brief` for a child, each refused with exit 2, plus `ready` and `show` output. This PNG is not in the published set; publish it as a shared picture if you want it in the question.
- No product code, ticket edits or skill edits.

## Folder and options

Folder: `~/dev/utils/researchreview/.pi/design/docket-u0h/<change>/<option>.png`. Published at pr-assets `0c1d496028a6d9fe3c56ed6a24e98935961d8ee4`. I checked all 23 blobs against the local PNGs: 23 of 23 have identical sha256.

| Option | File | What it is |
| --- | --- | --- |
| Results tab | `results-tab.png` | A new Decisions tab, "Results (1)". The note is read in the Decisions pane. The choice bar has "Send back with N comments" and a split Accept button whose chevron opens Accept and file tickets, discuss or park. The header collapses to one line when the note scrolls. |
| Questions card | `question-card.png` | The first card in Questions, counted in its badge. Its choices read like a question's answers: Accept, "Accept and next…" (which expands to three), and Send back. "Read" opens the note the way evidence opens, with "Back to review". |
| Ticket reader | `ticket-reader.png` | Nothing new in Decisions. The Board shows the research ticket in Blocked as "results to review". Its reader is the review: the note is in place, and the footer offers "After accepting: Accept only, File tickets, Discuss or Park", Send back, and Accept. The Accept label follows the pick. |

Inbox was not offered as an option because `view/messages.rs` says "Inbox is a reader, not another source of pending decisions."

| Change | today.png | Options |
| --- | --- | --- |
| review-1198-dark | yes (today the owner gets a 15-label multi-select gap question) | all three |
| review-658-light | yes | all three |
| comment-1198-light | no | all three |
| next-658-dark | no | all three |
| sent-back-1198-dark | no | all three |
| accepted-658-light | no | all three |
| unreadable-1198-light | no | all three |

## Evidence (evidence order)

Image: https://github.com/rpmessner/docket/blob/0c1d496028a6d9fe3c56ed6a24e98935961d8ee4/docket-u0h/review-1198-dark/today.png?raw=true
Image: https://github.com/rpmessner/docket/blob/0c1d496028a6d9fe3c56ed6a24e98935961d8ee4/docket-u0h/review-1198-dark/results-tab.png?raw=true
Image: https://github.com/rpmessner/docket/blob/0c1d496028a6d9fe3c56ed6a24e98935961d8ee4/docket-u0h/review-1198-dark/question-card.png?raw=true
Image: https://github.com/rpmessner/docket/blob/0c1d496028a6d9fe3c56ed6a24e98935961d8ee4/docket-u0h/review-1198-dark/ticket-reader.png?raw=true
Image: https://github.com/rpmessner/docket/blob/0c1d496028a6d9fe3c56ed6a24e98935961d8ee4/docket-u0h/review-658-light/today.png?raw=true
Image: https://github.com/rpmessner/docket/blob/0c1d496028a6d9fe3c56ed6a24e98935961d8ee4/docket-u0h/review-658-light/results-tab.png?raw=true
Image: https://github.com/rpmessner/docket/blob/0c1d496028a6d9fe3c56ed6a24e98935961d8ee4/docket-u0h/review-658-light/question-card.png?raw=true
Image: https://github.com/rpmessner/docket/blob/0c1d496028a6d9fe3c56ed6a24e98935961d8ee4/docket-u0h/review-658-light/ticket-reader.png?raw=true
Image: https://github.com/rpmessner/docket/blob/0c1d496028a6d9fe3c56ed6a24e98935961d8ee4/docket-u0h/comment-1198-light/results-tab.png?raw=true
Image: https://github.com/rpmessner/docket/blob/0c1d496028a6d9fe3c56ed6a24e98935961d8ee4/docket-u0h/comment-1198-light/question-card.png?raw=true
Image: https://github.com/rpmessner/docket/blob/0c1d496028a6d9fe3c56ed6a24e98935961d8ee4/docket-u0h/comment-1198-light/ticket-reader.png?raw=true
Image: https://github.com/rpmessner/docket/blob/0c1d496028a6d9fe3c56ed6a24e98935961d8ee4/docket-u0h/next-658-dark/results-tab.png?raw=true
Image: https://github.com/rpmessner/docket/blob/0c1d496028a6d9fe3c56ed6a24e98935961d8ee4/docket-u0h/next-658-dark/question-card.png?raw=true
Image: https://github.com/rpmessner/docket/blob/0c1d496028a6d9fe3c56ed6a24e98935961d8ee4/docket-u0h/next-658-dark/ticket-reader.png?raw=true
Image: https://github.com/rpmessner/docket/blob/0c1d496028a6d9fe3c56ed6a24e98935961d8ee4/docket-u0h/sent-back-1198-dark/results-tab.png?raw=true
Image: https://github.com/rpmessner/docket/blob/0c1d496028a6d9fe3c56ed6a24e98935961d8ee4/docket-u0h/sent-back-1198-dark/question-card.png?raw=true
Image: https://github.com/rpmessner/docket/blob/0c1d496028a6d9fe3c56ed6a24e98935961d8ee4/docket-u0h/sent-back-1198-dark/ticket-reader.png?raw=true
Image: https://github.com/rpmessner/docket/blob/0c1d496028a6d9fe3c56ed6a24e98935961d8ee4/docket-u0h/accepted-658-light/results-tab.png?raw=true
Image: https://github.com/rpmessner/docket/blob/0c1d496028a6d9fe3c56ed6a24e98935961d8ee4/docket-u0h/accepted-658-light/question-card.png?raw=true
Image: https://github.com/rpmessner/docket/blob/0c1d496028a6d9fe3c56ed6a24e98935961d8ee4/docket-u0h/accepted-658-light/ticket-reader.png?raw=true
Image: https://github.com/rpmessner/docket/blob/0c1d496028a6d9fe3c56ed6a24e98935961d8ee4/docket-u0h/unreadable-1198-light/results-tab.png?raw=true
Image: https://github.com/rpmessner/docket/blob/0c1d496028a6d9fe3c56ed6a24e98935961d8ee4/docket-u0h/unreadable-1198-light/question-card.png?raw=true
Image: https://github.com/rpmessner/docket/blob/0c1d496028a6d9fe3c56ed6a24e98935961d8ee4/docket-u0h/unreadable-1198-light/ticket-reader.png?raw=true

## ux-critique verdict per option

I used all the visual lenses and a heuristic evaluation. I skipped brand consistency because the repo has no mood, voice or tokens file. The details are in the design pack.

- **Results tab:** This option is the most visible and has the clearest choices. After the split-Accept fix the choices fit on one row. Its weakness is reading a long note in the roughly 390 px Decisions column (severity 2).
- **Questions card:** The choices are familiar because they work like question answers. The note and the choices are on separate screens, so the owner reads and comments away from the decision (recognition over recall, severity 2).
- **Ticket reader:** This option gives the best reading width and keeps the decision next to the note. It is the easiest to miss, because nothing in Decisions counts it; only the Board card and the project badge show it (severity 3).
- **All options:** The Board puts a waiting review in the red Blocked lane. Red means stopped, and this is an owner wait that should read orange, "needs you" (severity 2, left open for the build).

## Review (code-review on the diff against 1798934f)

- **Standards:**
  - Every hook is `#[cfg(test)]`. There is no `#[allow]` or `#[expect]`, and no interior mutability: the scene is a test-only `Shell` field copied into the shot snapshot.
  - Fixed:
    - A `Cell` thread-local scene, which clippy disallows.
    - Wildcard matches, replaced by exhaustive `Moment` matches.
    - Unchecked arithmetic, replaced by saturating operations.
    - `decision_items` going over 100 lines; the hook moved to `research_items`.
    - A note path that `docket check` refused (`.md` became `.txt`).
  - Open: none.
- **Spec:**
  - The pictures cover everything the ticket's Design goal asks for: the Results to review item, the note readable in place, section comments, the three choices, and the CLI refusal (pack and evidence PNG).
  - They follow the owner's three answers: research only, children wait, and a derived-from link.
  - Still open for the spec: whether decision tickets also need review, whether `derived_from` replaces `discovered_from`, where draft comments live, and whether research is marked by kind or by label.
- **Risk:** Nothing changes persistence, wire formats or public APIs. The only change outside test code is the extra cfg(test) field.

## Remaining work

- The owner picks Results tab, Questions card or Ticket reader. The coordinator files the question.
- Then a spec (`tight-spec`) settles the open data questions above, followed by an implementation round on a fresh branch. That round also needs the dispatch skill change: research close-out stops at review, and proposals cite note sections. That change goes through the skills coordinator.
- Discovered work, to file if you agree: owner waits on the Board show in red Blocked rather than orange "needs you". This happens today too, for existing owner holds.

## Commits and gate

- Branch `design/docket-u0h-research-review` is throwaway and should not be merged:
  - `f4d91812` design(docket-u0h): throwaway research review mockup harness
  - `e040142f` design(docket-u0h): split Accept button and shorter hint in the Results tab (ux-critique)
- Passing HEAD: `e040142f`.
- Final gate, locked and run from the main checkout: `flock /tmp/claude-1000/s/154433767668/scratchpad/gate.lock timeout 3600 python3 ~/.agents/skills/dispatch/scripts/closeout.py gate docket-u0h --gate 'nice -n 19 env CARGO_BUILD_JOBS=3 RUST_TEST_THREADS=3 scripts/gate.sh'` printed `check_gate docket-u0h: ok` and `gates design/docket-u0h-research-review: ok`.
- Also run while working: `cargo clippy -p docket-window --all-targets --all-features --locked` with warnings denied (clean) and `cargo fmt --all`.
- I started no child terminals, so none need killing, and no scratch windows were opened. Try it: none, because this is a mockups-only round.
