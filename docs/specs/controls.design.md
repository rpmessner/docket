# Design pack: controls that look like what they do

Spec: [controls.md](controls.md) · Drawn at: docket 5147a8d6 · Legend: + added, ~ changed, − removed

## Data

Skipped: the spec changes no table or column.

## State

Skipped: the spec has no state table and names no state event. Confirming a close, saving and undo keep the states they have today.

## Flows

Skipped: Data and State are both skipped. The clicks that change are listed under UI.

## UI

Mockups: `~/.cache/owner-chat/control-mockups/index.html`. The bar at the bottom switches look, buttons, page, card, window size and theme. "Every control" shows each kind in each state. The pages are Home and Triage as approved, with example tickets. Pictures are in `shots/` in the same folder: `compare.png` and `compare-actions.png` for the choices, and `sheet`, `home`, `triage`, `backlog` and `desk-narrow` for the result.

### What was chosen

| Choice | Options drawn | Picked |
| --- | --- | --- |
| Look | A: boxes only for actions. B: keys and fields. C: round and square | Buttons from B, dropdowns from A (docket-q-9fa0be42c5d96b9d). Tabs shown as in B |
| Fewer buttons | 1: on every row. 2: one button and a menu. 3: one strip | 2 (docket-q-5360b17cf11d0d0d) |

### Each kind, now and proposed

Now, from `face`, `rail_tab`, `menu`, `link` and `group` in `crates/docket-window/src/kit.rs`, and from the screens that use them:

| Kind | Now | Proposed |
| --- | --- | --- |
| Main button | filled 32 px box | ~ raised, filled |
| Button | outlined 32 px box | ~ raised, with a thicker bottom edge |
| Dropdown | the same outlined box, plus an arrow | ~ label and value, no box; a border inside forms |
| Choices | chips on a track, chosen one filled | ~ sunken track, chosen one raised |
| Tab | tinted box with an underline | ~ joined to its page; outlined in the top bar |
| Back, History, Results, Open on GitHub | outlined box | ~ link with an arrow |
| Hide tickets | outlined box | − replaced by an arrow on the heading |
| Icon tool | 32 px box | ~ no box until reached |
| "⋯" on rows and cards | not there | + |
| Approval dropdown on a ticket | outlined box holding actions | − its actions go to the button and "⋯" |
| Arrow half of Accept on results | second filled box | − goes behind "⋯" |

### Clicks that change

| Action | Now | Proposed |
| --- | --- | --- |
| Approve in Backlog, Work approvals or on a pull request | 1 | 1 |
| Approve from an open ticket | 2 | 1 |
| Accept a question, Done on a step | 1 | 1 |
| Keep in Backlog, Not now, Ask for more evidence, Cannot do | 1 | 2 |
| Close as stale | 1, then confirm | 2, then confirm |
| Send back, when there are blockers | 1 | 1 |
| Move to Backlog from an open ticket or Work approvals | 1 | 2 |

### States

| Kind | States drawn |
| --- | --- |
| Buttons | rest, hover, pressed, keyboard, unavailable, busy |
| Dropdown | rest, hover, open, keyboard, unavailable, in a form |
| Menu | open, first item highlighted, closing action last and red, refused action dimmed with its reason |
| Question card | nothing typed: Accept; something typed: Send answer |

Words that are new or changed:

| Where | Words |
| --- | --- |
| "⋯" tooltip | "More actions" |
| Chat icon tooltip | "Chat about this" |
| Refused in a menu | the action, then the reason: "Send back: only for blockers" |
| Question menu, once something is typed | "Accept the recommendation" |
| Step menu | "Done, with a result…", "Cannot do…" |

Empty, loading and error states of the pages don't change. Their "Try again" is a button.

### Contrast, measured on the mockup's colours

| Pair | Needs | Dark | Light |
| --- | --- | --- | --- |
| Text on a button | 4.5 | 8.2 | 12.3 |
| Text on a main button | 4.5 | 7.8 | 8.3 |
| Link on the page | 4.5 | 7.8 | 7.4 |
| Bottom edge against the page, cards and bars | 3.0 | 3.3 to 4.1 | 3.2 to 3.4 |
| Button sides against the page | none, decision 17 | 2.0 | 1.5 |

### Critique

Fixed while drawing:

- In greyscale, "History" and "Show 1 more" looked like plain text. Every link and fold now has an arrow.
- The selected tab's outline was too faint, so it uses the same edge as buttons.
- Triage showed Pause twice while its question was open.
- "Unavailable" was a faded button that still looked raised. It is now flat with a dashed edge.

Left open:

- Dropdowns without a box are the easiest control to miss. The label, the brighter value and the arrow carry it. If the owner overlooks one in use, the fallback is a faint fill at rest.
- Keep in Backlog now takes two clicks. For someone sorting many new tickets that adds up; check 8 covers it.
- Not drawn: List, Graph, project settings, picture viewer, pairing, results to review, and another machine's tab. They use the same kinds, and the build's before and after pictures must include them.
