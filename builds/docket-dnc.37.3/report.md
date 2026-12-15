# docket-dnc.37.3 — Split desk

Built on `feat/docket-dnc.37.3-split-desk` in `docket-split`. Clean worktree, no push. The starting checkout included `1a6790f` (ticket marks only) after the supplied base `98bb7a8`.

- `e1b890802eb6b0fe446f67a866557cff25e9179a` — pane layout, navigation, controls, evidence and pointer tests
- `37fe86365dfbdde8872977e3d81a4f237b0aa169` — README
- `5037dcfe2e8f84528ef8bded1f1a42a2e3479303` — selected card and pull drawer repo-switch checks

## Try it

Run `target/debug/docket ui` from this checkout. Board, List, Graph and Timeline share the left 65%; Questions stays on the right. Open a ticket and inspect question evidence, then try Focus tickets → Show decisions. Below 860 logical pixels switch between Tickets and Decisions. Pull requests still uses the whole window. The builds strip stays below both panes.

`crates/docket-window/src/desk.rs` adds a per-window `machine!` alongside `navigation.rs`. The latter supplies the ticket and question transitions. The layout event table is:

|From|Tickets|Decisions|Focus|Narrow|Wide|
|---|---|---|---|---|---|
|SplitTickets|SplitTickets|SplitDecisions|Focused|NarrowTickets|SplitTickets|
|SplitDecisions|SplitTickets|SplitDecisions|Focused|NarrowDecisions|SplitDecisions|
|Focused|Focused|SplitDecisions|SplitTickets|NarrowFocused|Focused|
|NarrowTickets|NarrowTickets|NarrowDecisions|refuse|NarrowTickets|SplitTickets|
|NarrowDecisions|NarrowTickets|NarrowDecisions|refuse|NarrowDecisions|SplitDecisions|
|NarrowFocused|NarrowFocused|NarrowDecisions|refuse|NarrowFocused|Focused|

`ui send board`, `list`, `graph`, `timeline` target Tickets. `questions`, `question ID`, `evidence`, `answer` target Decisions. `pulls` parks the ticket view. `tickets` and `decisions` switch sides without selecting a new view; `focus` toggles full-width Tickets on wide windows. Back/close use the active decision preview or pinned reading when applicable, otherwise the drawer. `ui state` retains `screen` and `selection` and adds `layout`, `tickets`, `ticket_selection`, `decisions`, `question`, `decision_repo` and scroll offsets. The CLI and wire changes need to ship together.

## Checks and review

- Red first: answering from Board returned `NotOnQuestions`; narrow state was missing. After the first pass the narrow pull toggle returned Questions and the active split still notified for visible questions. Both now have passing regression tests.
- Final `scripts/gate.sh` exit 0: **118 window tests passed**. Includes responses beside all four ticket views, focus and narrow toggles at 860/859 with selection and scrolling, repo changes with selected card, evidence and pull drawer, stale-response refusal, wire state, pointer hits, List keyboard and image controls. `docket check` valid; `git diff --check` clean.

```text
advisories ok, bans ok, licenses ok, sources ok
lint floor ok (68 entries, 6 crates)
test tests::platform_names_stay_in_platform ... ok
text guard ok (237 tests, 0 expectations)
Ran 10 tests in 0.257s
OK
```

- Standards review against `98bb7a8`: no protected files, lint exceptions or new dependencies. Headless GPUI lacks the visual test context’s selector lookup. The test-only `hit!` probes record painted bounds in the test app; coordinate tests remain for gesture distances, letterboxing and the unchanged builds strip. Shared merge points: `control.rs`, `view.rs`, `questions/cards.rs`, `input_tests.rs` and wire state.
- Spec review: the ticket’s five acceptance items are covered. Repo changes freeze a **read-only** snapshot of the selected card or pull description, with evidence kept on its side. Dismiss reveals the destination queue. This is not a live second checkout: drafts aren’t carried to another repo and the old card cannot answer or approve there. Pull requests docking and a project picker remain outside this slice.
- Scratch Harbor and Atlas only. Verified PID and repo before driving, answered one made-up confirm with no asker, checked the receipt. Workspace 15 silent; all scratch windows closed. Final Hyprland check found only PID 36684 with a different runtime directory.

## Capture critique and defaults

[Before](evidence/before.png) · [wide](evidence/wide.png) · [Board](evidence/board.png) · [List](evidence/list.png) · [Graph](evidence/graph.png) · [Timeline](evidence/timeline.png) · [Focus](evidence/focus.png) · [narrow Tickets](evidence/narrow-tickets.png) · [narrow Decisions](evidence/narrow-decisions.png) · [repo changed](evidence/repo-changed.png) · [receipt](evidence/receipt.png)

- Clickability, minor fixed: static family names looked like tabs. They are now bold and muted, omitted under the narrow toggle instead of repeated. Selected tabs have an underline; Accept retains the solid fill. Action clarity and discoverability pass.
- State visibility, minor fixed: the pinned card had large blank gaps and an unlabeled “yes”. Empty fields are omitted and the recommendation is labelled. Origin and destination stay above the reading.
- At 2536×1392 the split has ample space. At 1198×689 the secondary Not now button wraps but stays visible. At 760×689 one job fills the pane. Keep 860 for owner testing. Keep the repo pin too; if switching while drafting is common, consider saving a per-repo draft in memory rather than making the old copy actionable.
