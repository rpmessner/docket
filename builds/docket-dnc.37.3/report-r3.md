# docket-dnc.37.3 round 3 — ticket reading on the right

Run `target/debug/docket ui` in `docket-split`. Open a pull request, click a ticket on the left, then click another. The selected row changes without moving the finder. Open a document, then press Escape twice: first the ticket returns, then the same pull request. Try it again from Focus tickets; closing restores full width.

- `f456fcbb251752335fcb3a9018ec367f05e3f77c` — reader, navigation, controls and tests
- `b3cac8efd54a390c6044754237cc6eee1c80b89a` — README

Both hooks passed. Clean `feat/docket-dnc.37.3-split-desk`, no push, PR or merge.

## Navigation

`navigation.rs` retains the four finder-specific ticket/document pairs for compatibility. `Close` from each document now has the same Return effect as Back, not Clear. `desk.rs` holds the underlying Questions, Evidence, Pulls or PullReading state unchanged while the ticket covers it, including its scroll handles and any open image. It needed distinct reading states: an ordinary split and one opened from Focus look alike but have different Close destinations, including after a resize.

| Origin | Read / replace | Document Close | Ticket Close |
| --- | --- | --- | --- |
| Split | SplitReading | same ticket | SplitTickets, prior decision visible |
| Focused | ReadingFromFocus | same ticket | Focused |
| Narrow | NarrowReading | same ticket | NarrowTickets |
| Narrow from Focus | NarrowReadingFromFocus | same ticket | NarrowFocused |

Narrow/Wide preserves the return target. A Decisions tab uncovers the pane and goes there. A repo change pins the ticket ID/title above the new queue; its link reopens the ticket by original checkout path, not just ID. The old `drawer.rs` sections, Go store actions, Markdown and document/evidence handlers are reused by `ticket_reading`; there is no fixed-width drawer left. Dependency links replace the ticket as before. The old drawer had Waiting on and Unblocks but not actual children, so direct child links now use that same path. No ticket history stack.

`ui send select ID` and `close` exercised on a live scratch window. `ui state` retains legacy `screen` names and reports e.g. `tickets: Timeline`, `decisions: Ticket`, `ticket_selection: harbor-wzb.1`, `close_to: PullReading`. The wire field `close_to` is optional. Divider integration: `desk.rs` split states, `view/panes.rs` and `timeline/view.rs` are the main overlap. No new split width calculation.

## Checks

Red first: the base replaced Dashboard with Reading, hid the second Timeline row, and left Questions hidden when reading from Focus. Pointer tests now check all four finder bounds and selection, pan/zoom and scroll, nonzero List offsets in both layouts, question and pull scroll restoration, evidence, screenshot viewer, second ticket, child link, document Close, question link, Escape, Focus and the repo pin. Updated two round-2 expectations that assumed simultaneous left drawer and right decision content; they verify restoration after closing instead. The approval regressions and Graph batch tests still pass.

`scripts/gate.sh` exit 0, **129 window tests passed**, no failures or warnings. `docket check` valid, `git diff --check 66c8928...HEAD` clean.

```text
advisories ok, bans ok, licenses ok, sources ok
lint floor ok (68 entries, 6 crates)
test tests::platform_names_stay_in_platform ... ok
text guard ok (249 tests, 0 expectations)
Ran 10 tests in 0.322s
OK
```

Scratch Harbor/Atlas only, stub GitHub responses, isolated runtime/config, workspace 15 silent. Verified a scratch Go mark appeared under `.git/docket/go` and was removed by clear. Closed all six scratch PIDs; final Hyprland check found only PID 847318 using `/run/user/1000`, not the scratch runtime.

## Captures and critique

- 1198 × 689: [Board](evidence/r3-owner-board.png) · [List](evidence/r3-owner-list.png) · [Graph](evidence/r3-owner-graph.png) · [Timeline](evidence/r3-owner-timeline.png) · [document](evidence/r3-document.png) · [Close to pull](evidence/r3-after-close.png) · [Close to Questions](evidence/r3-after-questions.png) · [pin](evidence/r3-pin.png)
- [Focus](evidence/r3-focus.png) · [reading from Focus](evidence/r3-from-focus.png) · [after Focus Close](evidence/r3-after-focus.png) · [marked](evidence/r3-marked.png) · [children](evidence/r3-children.png) · [blocker](evidence/r3-blocker.png)
- 2536 × 1392: [Board](evidence/r3-wide-board.png) · [List](evidence/r3-wide-list.png) · [Graph](evidence/r3-wide-graph.png) · [Timeline](evidence/r3-wide-timeline.png) · [document](evidence/r3-wide-document.png)
- 760 × 689: [List](evidence/r3-narrow-list.png) · [ticket](evidence/r3-narrow.png) · [document](evidence/r3-narrow-document.png) · [after Close](evidence/r3-narrow-after.png) · [Decisions](evidence/r3-narrow-decisions.png)

Composition: the two counts were stacked under Show decisions, increasing the button from 29 to 69 px and shifting the board. Fixed inline alignment and added a height regression. A Graph question badge covered the unblock count; reserved space for it. The title has its own header line so long titles do not squeeze Close. At wide width the graph has room around its centred nodes; the reader stays aligned to the split. Narrow keeps both toggles visible.

Affordance: selected tickets remain marked, Close stays above scrolling content and Go · clear retains its filled state. Fixed List’s misleading Esc clears hint during reading and a keyboard regression where Enter stopped reopening after Escape. No remaining issues seen in the captures.

## Review against 66c8928a3a308f20a3f792be270363f19cdcd9bc

**Standards — ready.** No protected files, lint exceptions or dependency changes. Navigation and return targets use the existing exhaustive machines. No open findings.

**Spec — ready.** Finder, reading, return, pin, control and approval paths covered above. No open findings. Not evaluated: the separate drag-divider branch, real approvals or deployment to the owner’s running window.
