# docket-qy5 · Your steps — design round only

**Recommend Filled dot.** It replaces the false checkbox with the existing 7 px spot in `needs_you`, keeps the text aligned with the finished tick and leaves Done as the only way to finish without a result.

## What the window draws today

Source: `b6527d180fd1ad76ffb6688e7f2aba1f57caf905`, paths relative to `crates/docket-window/src/`.

- Plain steps: `steps.rs:381–425` draws `Icon::Square` at 13 px in `t.needs_you`. The square has no click handler. The plain row has a bottom divider, not a needs-you edge.
- **Yes, the multi-action card differs in both ways shown.** The details branch returns before the square (`steps.rs:381–409`); `steps/rich.rs:215–243,260–285` draws a heading without a square. `steps.rs:518–540,563–595` adds a flexible spacer only for plain rows, putting Add result, Cannot do, Done on the right. Rich rows start on the left with Done, Add result, Cannot do.
- `steps/rich.rs:328–361` numbers actions 1, 2, 3 and renders one set of controls for the step. `crates/docket-core/src/repository/store/steps/details.rs:16–21` has no completion field on Instruction. As agreed with t1fx, no fictional completed action; all options affect the whole step only.
- `steps.rs:166–200,282–309`: Show done becomes Hide done when expanded. Only Done gets `Icon::Check` in `t.closed` (13 px). Cannot do has its own wording and no tick. `menu/popup.rs:57–58` also uses Square for Pin and Check for Unpin; leave those alone.
- `assets/` and `theme/widgets.rs:44–51` include check, square, circle-check, chevron-down/left/right, files, file-text, git-branch, git-compare, github, layers, loader-circle, messages-square, monitor, refresh-cw, server, square-pen, terminal and x. Archive and clock SVGs are on disk but not in that enum. `theme/widgets.rs:102–112` supplies the spot. No new Lucide asset needed for any option.

## Design pack · UI

Offscreen Chromium captures of a throwaway HTML prototype (`.pi/design/steps.html`), not live GPUI screenshots. Made-up rows, bundled Geist and Lucide paths, default palette from `theme.rs:54–117`. Full-width decisions pane studies, not whole-window layout tests. Today comes first. Both panels abbreviate surrounding chrome and omit the rich card’s Expect lines and Agent next text to isolate the marks. All proposals distinguish Cannot do with `colors[2]` on the words, keeping Done’s tick. Expanded history has two Done and one Cannot do. The link, instruction lines, controls, order and counts match across each pair.

Folder: `~/dev/utils/docket-stepmark-round/.pi/design/docket-qy5/`. Changes: `compact` = 658 px; `wide` = 1198 px. Coordinator’s pr-assets commit: `01abe6d5875d4e05a6711c533fae353776225dc3`.

### Filled dot (B) → compact, wide

Noninteractive needs-you spot beside the first line, including the rich heading. No marks on numbered actions.

Image: https://github.com/rpmessner/docket/blob/01abe6d5875d4e05a6711c533fae353776225dc3/docket-qy5/compact/dot-658.png?raw=true
Image: https://github.com/rpmessner/docket/blob/01abe6d5875d4e05a6711c533fae353776225dc3/docket-qy5/wide/dot-1198.png?raw=true

### No mark (A) → compact, wide

Text starts at the content edge. A new thin 2 px needs-you edge runs beside the open row or card. It frees space but offers a less direct counterpart to the tick.

Image: https://github.com/rpmessner/docket/blob/01abe6d5875d4e05a6711c533fae353776225dc3/docket-qy5/compact/edge-658.png?raw=true
Image: https://github.com/rpmessner/docket/blob/01abe6d5875d4e05a6711c533fae353776225dc3/docket-qy5/wide/edge-1198.png?raw=true

### Checkbox (C) → compact, wide

Rest, hover fill and keyboard focus ring shown in the header. Fitts’s law: use a 24 px pointer target around the 18 px box. Click or Space means Done for the entire step, not a reversible toggle. The prototype routes it to the same in-memory button. Real implementation would reuse `steps.rs:597–607,671–676`, suppressing the shortcut while editing or saving. This intentionally changes the ticket’s no-checkbox constraint and adds a second completion target near selectable text.

Image: https://github.com/rpmessner/docket/blob/01abe6d5875d4e05a6711c533fae353776225dc3/docket-qy5/compact/control-658.png?raw=true
Image: https://github.com/rpmessner/docket/blob/01abe6d5875d4e05a6711c533fae353776225dc3/docket-qy5/wide/control-1198.png?raw=true

## Data, state and flows

Data: skipped, no table or column change. State: no new state or transition. Flows: A/B unchanged; C adds an entry to the existing Done path: open → Done or checkbox → Saving… → Done in history, or stay open with the existing inline error. Empty (“Nothing needs you here.”), unreadable and loading states unchanged. No real store involved.

## Review and verification

- Standards: empty tracked diff and log against the base; no code reviewable or prototype commits. Reviewed ignored artifacts directly. No protected files or product changes.
- Spec: fixed bottom clipping in the first render. Six distinct PNGs; ImageMagick verified three 658×1344 and three 1198×1344, identical first-panel pixel signatures per width. Inspected all six and matched every local Git blob hash to the pinned tree. No critical or important open findings for the design round.
- Visual review: hierarchy, typography, grouping and density stayed consistent across options. Affordance trade-off: C retains the square and can trigger accidental completion; prefer B. Contrast against the card: needs-you 8.54:1, focus 6.98:1. Cannot do on background 7.08:1. Existing secondary button borders are faint (1.61:1 on card), unchanged; labels remain legible. No brand guide found.
- Risk: no persistence, protocol, public API, shared config or concurrency changes. No child terminals or desktop windows started.
- Final check: `docket check` in main returned `valid:true`, `errors:[]`; unrelated claimed/not-running warnings for docket-4bo.13, docket-lqi.9 and docket-lqi.16. No Rust gate or product tests per design-only brief. Native rendering, keyboard and store behavior remain for the real build after owner selection. Ticket remains in progress.
