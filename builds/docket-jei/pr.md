## Summary

Tickets: docket-jei
Design: docket-jei docket-q-ae40db3ea3e05dee b32d8cd39eb8ea55e6101f2258b8193d97ede9ff2435b03f9c90cbcf8068b05f Herdr look
Visual change: docket-jei/board: State-coloured headings, dots, working rings and card stripes; project initials and one attention total per project.
Visual change: docket-jei/work: Plain clickable titles, orange Needs you pills, tinted batch preview, approval marks and coloured waits.
Visual change: docket-jei/pulls: Stripes and status chips distinguish checks, conflicts, sent back and approved; delivery warnings stay separate from approval.
Visual change: docket-jei/question: Question type icon, recommendation chip, attention count and selected-card outline.
Visual change: docket-jei/timeline: Idle rail and legend in orange, commit in accent, status marker in green, and coloured outcomes.
Visual change: docket-jei/diff: Added and removed lines get green and red text and washes, with accented hunk headers.
Visual change: docket-jei/error: Red error icon and text on Work approvals; red errors and orange warnings across notices and readers.
Visual change: docket-jei/light: Light Board uses the same roles with contrast-adjusted inks.
Visual change: docket-jei/list: Compact rows, state marks, muted details and orange owner waits.
Visual change: docket-jei/graph: Shared tabs, filters, project sections, finished batch counts and red batch errors.
Visual change: docket-jei/backlog: Shared primary and secondary buttons, tab styling, project sections and footer warnings.
Visual change: docket-jei/picker: Selected project surface, count chips, chevron, warnings and measured shortcuts.
Visual change: docket-jei/steps: Open and done marks, monospace command chips, delivery and failure colours. Four counted queues fit the default 1198 split.
Visual change: docket-jei/machine: Local and remote icons, selected machine surface, remote approval state and answer feedback colours.
Visual change: docket-jei/design-card: Design metadata, recommendation and choice controls share the window’s pills and buttons. Preview wells, loading and failure colours, inline Retry and a compact slideshow toolbar keep the reply row and Close visible at both widths.

The colour is back, in the look you chose: Herdr's design system (its tab strips, pills, buttons, card anatomy, icons and type) built from docket's own widgets, with every colour taken from your Omarchy theme. Nothing here depends on Herdr being installed.

```text
What carries information now
  state        blocked red, ready green, building yellow ring, done muted: headings, dots, card stripes
  needs you    orange pills and counts; one total per project, the breakdown inside it
  pull requests  stripe and chip per status: failing, conflicts, sent back, mergeable, approved
  outcomes     errors red, warnings orange, delivered or recorded in a finished ink; diffs green and red
What is new underneath
  bundled assets   21 Lucide icons, the GitHub mark, Geist (with licence notices); no new code dependency
  shared widgets   one tab, pill, button and card frame used by every screen, including the new design question card
```

## Try it

After this is installed: open the Board, then Decisions, Pull requests and Work approvals. At the default width all four queues with their counts should fit; the orange total on a project opens its breakdown; clicking a work title still opens the ticket. Then switch your Omarchy theme: the window should follow.

## Evidence

Captured: 8dc1f5a891573b469f60122a7c6f22e3a9124c68 1f047d503091d1ede900d0c193c55a031e78ab98 (offscreen renders, made-up data, the same data and width on both sides of each pair).

| Change | Before | After |
| --- | --- | --- |
| docket-jei/board | ![before 658](https://github.com/rpmessner/docket/blob/5f6084f999d918e320cf6ecb83e41c57972b9cbe/docket-jei/board/board-658-before.png?raw=true) | ![after 658](https://github.com/rpmessner/docket/blob/5f6084f999d918e320cf6ecb83e41c57972b9cbe/docket-jei/board/board-658-after.png?raw=true) |
| docket-jei/board | ![before 1198](https://github.com/rpmessner/docket/blob/5f6084f999d918e320cf6ecb83e41c57972b9cbe/docket-jei/board/board-1198-before.png?raw=true) | ![after 1198](https://github.com/rpmessner/docket/blob/5f6084f999d918e320cf6ecb83e41c57972b9cbe/docket-jei/board/board-1198-after.png?raw=true) |
| docket-jei/work | ![before 658](https://github.com/rpmessner/docket/blob/5f6084f999d918e320cf6ecb83e41c57972b9cbe/docket-jei/work/work-658-before.png?raw=true) | ![after 658](https://github.com/rpmessner/docket/blob/5f6084f999d918e320cf6ecb83e41c57972b9cbe/docket-jei/work/work-658-after.png?raw=true) |
| docket-jei/work | ![before 1198](https://github.com/rpmessner/docket/blob/5f6084f999d918e320cf6ecb83e41c57972b9cbe/docket-jei/work/work-1198-before.png?raw=true) | ![after 1198](https://github.com/rpmessner/docket/blob/5f6084f999d918e320cf6ecb83e41c57972b9cbe/docket-jei/work/work-1198-after.png?raw=true) |
| docket-jei/pulls | ![before 658](https://github.com/rpmessner/docket/blob/5f6084f999d918e320cf6ecb83e41c57972b9cbe/docket-jei/pulls/pulls-658-before.png?raw=true) | ![after 658](https://github.com/rpmessner/docket/blob/5f6084f999d918e320cf6ecb83e41c57972b9cbe/docket-jei/pulls/pulls-658-after.png?raw=true) |
| docket-jei/pulls | ![before 1198](https://github.com/rpmessner/docket/blob/5f6084f999d918e320cf6ecb83e41c57972b9cbe/docket-jei/pulls/pulls-1198-before.png?raw=true) | ![after 1198](https://github.com/rpmessner/docket/blob/5f6084f999d918e320cf6ecb83e41c57972b9cbe/docket-jei/pulls/pulls-1198-after.png?raw=true) |
| docket-jei/question | ![before 658](https://github.com/rpmessner/docket/blob/5f6084f999d918e320cf6ecb83e41c57972b9cbe/docket-jei/question/question-658-before.png?raw=true) | ![after 658](https://github.com/rpmessner/docket/blob/5f6084f999d918e320cf6ecb83e41c57972b9cbe/docket-jei/question/question-658-after.png?raw=true) |
| docket-jei/question | ![before 1198](https://github.com/rpmessner/docket/blob/5f6084f999d918e320cf6ecb83e41c57972b9cbe/docket-jei/question/question-1198-before.png?raw=true) | ![after 1198](https://github.com/rpmessner/docket/blob/5f6084f999d918e320cf6ecb83e41c57972b9cbe/docket-jei/question/question-1198-after.png?raw=true) |
| docket-jei/timeline | ![before 658](https://github.com/rpmessner/docket/blob/5f6084f999d918e320cf6ecb83e41c57972b9cbe/docket-jei/timeline/timeline-658-before.png?raw=true) | ![after 658](https://github.com/rpmessner/docket/blob/5f6084f999d918e320cf6ecb83e41c57972b9cbe/docket-jei/timeline/timeline-658-after.png?raw=true) |
| docket-jei/timeline | ![before 1198](https://github.com/rpmessner/docket/blob/5f6084f999d918e320cf6ecb83e41c57972b9cbe/docket-jei/timeline/timeline-1198-before.png?raw=true) | ![after 1198](https://github.com/rpmessner/docket/blob/5f6084f999d918e320cf6ecb83e41c57972b9cbe/docket-jei/timeline/timeline-1198-after.png?raw=true) |
| docket-jei/diff | ![before 658](https://github.com/rpmessner/docket/blob/5f6084f999d918e320cf6ecb83e41c57972b9cbe/docket-jei/diff/diff-658-before.png?raw=true) | ![after 658](https://github.com/rpmessner/docket/blob/5f6084f999d918e320cf6ecb83e41c57972b9cbe/docket-jei/diff/diff-658-after.png?raw=true) |
| docket-jei/diff | ![before 1198](https://github.com/rpmessner/docket/blob/5f6084f999d918e320cf6ecb83e41c57972b9cbe/docket-jei/diff/diff-1198-before.png?raw=true) | ![after 1198](https://github.com/rpmessner/docket/blob/5f6084f999d918e320cf6ecb83e41c57972b9cbe/docket-jei/diff/diff-1198-after.png?raw=true) |
| docket-jei/error | ![before 658](https://github.com/rpmessner/docket/blob/5f6084f999d918e320cf6ecb83e41c57972b9cbe/docket-jei/error/error-658-before.png?raw=true) | ![after 658](https://github.com/rpmessner/docket/blob/5f6084f999d918e320cf6ecb83e41c57972b9cbe/docket-jei/error/error-658-after.png?raw=true) |
| docket-jei/error | ![before 1198](https://github.com/rpmessner/docket/blob/5f6084f999d918e320cf6ecb83e41c57972b9cbe/docket-jei/error/error-1198-before.png?raw=true) | ![after 1198](https://github.com/rpmessner/docket/blob/5f6084f999d918e320cf6ecb83e41c57972b9cbe/docket-jei/error/error-1198-after.png?raw=true) |
| docket-jei/light | ![before 658](https://github.com/rpmessner/docket/blob/5f6084f999d918e320cf6ecb83e41c57972b9cbe/docket-jei/light/light-658-before.png?raw=true) | ![after 658](https://github.com/rpmessner/docket/blob/5f6084f999d918e320cf6ecb83e41c57972b9cbe/docket-jei/light/light-658-after.png?raw=true) |
| docket-jei/light | ![before 1198](https://github.com/rpmessner/docket/blob/5f6084f999d918e320cf6ecb83e41c57972b9cbe/docket-jei/light/light-1198-before.png?raw=true) | ![after 1198](https://github.com/rpmessner/docket/blob/5f6084f999d918e320cf6ecb83e41c57972b9cbe/docket-jei/light/light-1198-after.png?raw=true) |
| docket-jei/list | ![before 658](https://github.com/rpmessner/docket/blob/5f6084f999d918e320cf6ecb83e41c57972b9cbe/docket-jei/list/list-658-before.png?raw=true) | ![after 658](https://github.com/rpmessner/docket/blob/5f6084f999d918e320cf6ecb83e41c57972b9cbe/docket-jei/list/list-658-after.png?raw=true) |
| docket-jei/list | ![before 1198](https://github.com/rpmessner/docket/blob/5f6084f999d918e320cf6ecb83e41c57972b9cbe/docket-jei/list/list-1198-before.png?raw=true) | ![after 1198](https://github.com/rpmessner/docket/blob/5f6084f999d918e320cf6ecb83e41c57972b9cbe/docket-jei/list/list-1198-after.png?raw=true) |
| docket-jei/graph | ![before 658](https://github.com/rpmessner/docket/blob/5f6084f999d918e320cf6ecb83e41c57972b9cbe/docket-jei/graph/graph-658-before.png?raw=true) | ![after 658](https://github.com/rpmessner/docket/blob/5f6084f999d918e320cf6ecb83e41c57972b9cbe/docket-jei/graph/graph-658-after.png?raw=true) |
| docket-jei/graph | ![before 1198](https://github.com/rpmessner/docket/blob/5f6084f999d918e320cf6ecb83e41c57972b9cbe/docket-jei/graph/graph-1198-before.png?raw=true) | ![after 1198](https://github.com/rpmessner/docket/blob/5f6084f999d918e320cf6ecb83e41c57972b9cbe/docket-jei/graph/graph-1198-after.png?raw=true) |
| docket-jei/backlog | ![before 658](https://github.com/rpmessner/docket/blob/5f6084f999d918e320cf6ecb83e41c57972b9cbe/docket-jei/backlog/backlog-658-before.png?raw=true) | ![after 658](https://github.com/rpmessner/docket/blob/5f6084f999d918e320cf6ecb83e41c57972b9cbe/docket-jei/backlog/backlog-658-after.png?raw=true) |
| docket-jei/backlog | ![before 1198](https://github.com/rpmessner/docket/blob/5f6084f999d918e320cf6ecb83e41c57972b9cbe/docket-jei/backlog/backlog-1198-before.png?raw=true) | ![after 1198](https://github.com/rpmessner/docket/blob/5f6084f999d918e320cf6ecb83e41c57972b9cbe/docket-jei/backlog/backlog-1198-after.png?raw=true) |
| docket-jei/picker | ![before 658](https://github.com/rpmessner/docket/blob/5f6084f999d918e320cf6ecb83e41c57972b9cbe/docket-jei/picker/picker-658-before.png?raw=true) | ![after 658](https://github.com/rpmessner/docket/blob/5f6084f999d918e320cf6ecb83e41c57972b9cbe/docket-jei/picker/picker-658-after.png?raw=true) |
| docket-jei/picker | ![before 1198](https://github.com/rpmessner/docket/blob/5f6084f999d918e320cf6ecb83e41c57972b9cbe/docket-jei/picker/picker-1198-before.png?raw=true) | ![after 1198](https://github.com/rpmessner/docket/blob/5f6084f999d918e320cf6ecb83e41c57972b9cbe/docket-jei/picker/picker-1198-after.png?raw=true) |
| docket-jei/steps | ![before 658](https://github.com/rpmessner/docket/blob/5f6084f999d918e320cf6ecb83e41c57972b9cbe/docket-jei/steps/steps-658-before.png?raw=true) | ![after 658](https://github.com/rpmessner/docket/blob/5f6084f999d918e320cf6ecb83e41c57972b9cbe/docket-jei/steps/steps-658-after.png?raw=true) |
| docket-jei/steps | ![before 1198](https://github.com/rpmessner/docket/blob/5f6084f999d918e320cf6ecb83e41c57972b9cbe/docket-jei/steps/steps-1198-before.png?raw=true) | ![after 1198](https://github.com/rpmessner/docket/blob/5f6084f999d918e320cf6ecb83e41c57972b9cbe/docket-jei/steps/steps-1198-after.png?raw=true) |
| docket-jei/machine | ![before 658](https://github.com/rpmessner/docket/blob/5f6084f999d918e320cf6ecb83e41c57972b9cbe/docket-jei/machine/machine-658-before.png?raw=true) | ![after 658](https://github.com/rpmessner/docket/blob/5f6084f999d918e320cf6ecb83e41c57972b9cbe/docket-jei/machine/machine-658-after.png?raw=true) |
| docket-jei/machine | ![before 1198](https://github.com/rpmessner/docket/blob/5f6084f999d918e320cf6ecb83e41c57972b9cbe/docket-jei/machine/machine-1198-before.png?raw=true) | ![after 1198](https://github.com/rpmessner/docket/blob/5f6084f999d918e320cf6ecb83e41c57972b9cbe/docket-jei/machine/machine-1198-after.png?raw=true) |
| docket-jei/design-card | ![before 658 open](https://github.com/rpmessner/docket/blob/5f6084f999d918e320cf6ecb83e41c57972b9cbe/docket-jei/design-card/design-card-658-before.png?raw=true) | ![after 658 open](https://github.com/rpmessner/docket/blob/5f6084f999d918e320cf6ecb83e41c57972b9cbe/docket-jei/design-card/design-card-658-after.png?raw=true) |
| docket-jei/design-card | ![before 1198 open](https://github.com/rpmessner/docket/blob/5f6084f999d918e320cf6ecb83e41c57972b9cbe/docket-jei/design-card/design-card-1198-before.png?raw=true) | ![after 1198 open](https://github.com/rpmessner/docket/blob/5f6084f999d918e320cf6ecb83e41c57972b9cbe/docket-jei/design-card/design-card-1198-after.png?raw=true) |
| docket-jei/design-card | ![before 658 resting](https://github.com/rpmessner/docket/blob/5f6084f999d918e320cf6ecb83e41c57972b9cbe/docket-jei/design-card/design-card-resting-658-before.png?raw=true) | ![after 658 resting](https://github.com/rpmessner/docket/blob/5f6084f999d918e320cf6ecb83e41c57972b9cbe/docket-jei/design-card/design-card-resting-658-after.png?raw=true) |
| docket-jei/design-card | ![before 1198 resting](https://github.com/rpmessner/docket/blob/5f6084f999d918e320cf6ecb83e41c57972b9cbe/docket-jei/design-card/design-card-resting-1198-before.png?raw=true) | ![after 1198 resting](https://github.com/rpmessner/docket/blob/5f6084f999d918e320cf6ecb83e41c57972b9cbe/docket-jei/design-card/design-card-resting-1198-after.png?raw=true) |
| docket-jei/design-card | ![before 658 slideshow](https://github.com/rpmessner/docket/blob/5f6084f999d918e320cf6ecb83e41c57972b9cbe/docket-jei/design-card/design-card-slideshow-658-before.png?raw=true) | ![after 658 slideshow](https://github.com/rpmessner/docket/blob/5f6084f999d918e320cf6ecb83e41c57972b9cbe/docket-jei/design-card/design-card-slideshow-658-after.png?raw=true) |
| docket-jei/design-card | ![before 1198 slideshow](https://github.com/rpmessner/docket/blob/5f6084f999d918e320cf6ecb83e41c57972b9cbe/docket-jei/design-card/design-card-slideshow-1198-before.png?raw=true) | ![after 1198 slideshow](https://github.com/rpmessner/docket/blob/5f6084f999d918e320cf6ecb83e41c57972b9cbe/docket-jei/design-card/design-card-slideshow-1198-after.png?raw=true) |
| docket-jei/design-card | ![before 658 failed](https://github.com/rpmessner/docket/blob/5f6084f999d918e320cf6ecb83e41c57972b9cbe/docket-jei/design-card/design-card-failed-658-before.png?raw=true) | ![after 658 failed](https://github.com/rpmessner/docket/blob/5f6084f999d918e320cf6ecb83e41c57972b9cbe/docket-jei/design-card/design-card-failed-658-after.png?raw=true) |
| docket-jei/design-card | ![before 1198 failed](https://github.com/rpmessner/docket/blob/5f6084f999d918e320cf6ecb83e41c57972b9cbe/docket-jei/design-card/design-card-failed-1198-before.png?raw=true) | ![after 1198 failed](https://github.com/rpmessner/docket/blob/5f6084f999d918e320cf6ecb83e41c57972b9cbe/docket-jei/design-card/design-card-failed-1198-after.png?raw=true) |
| docket-jei/design-card | ![before 658 loading](https://github.com/rpmessner/docket/blob/5f6084f999d918e320cf6ecb83e41c57972b9cbe/docket-jei/design-card/design-card-loading-658-before.png?raw=true) | ![after 658 loading](https://github.com/rpmessner/docket/blob/5f6084f999d918e320cf6ecb83e41c57972b9cbe/docket-jei/design-card/design-card-loading-658-after.png?raw=true) |
| docket-jei/design-card | ![before 1198 loading](https://github.com/rpmessner/docket/blob/5f6084f999d918e320cf6ecb83e41c57972b9cbe/docket-jei/design-card/design-card-loading-1198-before.png?raw=true) | ![after 1198 loading](https://github.com/rpmessner/docket/blob/5f6084f999d918e320cf6ecb83e41c57972b9cbe/docket-jei/design-card/design-card-loading-1198-after.png?raw=true) |
| docket-jei/design-card | ![before 658 answered](https://github.com/rpmessner/docket/blob/5f6084f999d918e320cf6ecb83e41c57972b9cbe/docket-jei/design-card/design-card-answered-658-before.png?raw=true) | ![after 658 answered](https://github.com/rpmessner/docket/blob/5f6084f999d918e320cf6ecb83e41c57972b9cbe/docket-jei/design-card/design-card-answered-658-after.png?raw=true) |
| docket-jei/design-card | ![before 1198 answered](https://github.com/rpmessner/docket/blob/5f6084f999d918e320cf6ecb83e41c57972b9cbe/docket-jei/design-card/design-card-answered-1198-before.png?raw=true) | ![after 1198 answered](https://github.com/rpmessner/docket/blob/5f6084f999d918e320cf6ecb83e41c57972b9cbe/docket-jei/design-card/design-card-answered-1198-after.png?raw=true) |
| docket-jei/design-card | ![before 658 superseded](https://github.com/rpmessner/docket/blob/5f6084f999d918e320cf6ecb83e41c57972b9cbe/docket-jei/design-card/design-card-superseded-658-before.png?raw=true) | ![after 658 superseded](https://github.com/rpmessner/docket/blob/5f6084f999d918e320cf6ecb83e41c57972b9cbe/docket-jei/design-card/design-card-superseded-658-after.png?raw=true) |
| docket-jei/design-card | ![before 1198 superseded](https://github.com/rpmessner/docket/blob/5f6084f999d918e320cf6ecb83e41c57972b9cbe/docket-jei/design-card/design-card-superseded-1198-before.png?raw=true) | ![after 1198 superseded](https://github.com/rpmessner/docket/blob/5f6084f999d918e320cf6ecb83e41c57972b9cbe/docket-jei/design-card/design-card-superseded-1198-after.png?raw=true) |

- Rendered tests cover the Board, attention counts, recommendation, diffs, reader errors, the idle legend, approval, failure, send-back and step failure, at both widths.
- The build's own inspection caught and fixed: a clipped remote review action, a lost pull request title selection, four counted queues overflowing at 1198, the design card's Close button wrapping onto its own row, and a Needs you pill left on answered cards.
- `scripts/gate.sh` exits 0 at this head, which includes everything merged through 179.

**Not verified:**
- Not run in your live window, and switching the Omarchy theme while it is open was not exercised; captures are offscreen in one dark and one light palette.
- The paired viewer, right-click menus and far pull request card are separate builds and will be brought into this look as they land.

## Merge Danger

**Door:** two-way

**Blast Radius:** large

Every screen of the window changes appearance. Behaviour is unchanged: approval, questions, steps and selection keep their existing tests.

🤖 Generated with [Claude Code](https://claude.com/claude-code)
