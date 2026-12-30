# Controls that look like what they do

Status: approved by the owner on 2026-12-27 (docket-q-5d7ea5343b7721c1). Ticket: docket-1d6. Owner answers: docket-q-9fa0be42c5d96b9d (the look), docket-q-5360b17cf11d0d0d (fewer buttons). Design pack: [controls.design.md](controls.design.md). Builds on [home.md](home.md) and [triage.md](triage.md).

## Goal

In every docket screen, a button, a dropdown, a tab and a link look different at a glance, and each row or card shows at most one button with words.

## Why

The owner is "still a bit unhappy with how the dropdowns, buttons and tabs all look very similar; lots of buttons too". Today one function draws nearly every control as the same 32 px box. A dropdown is that box with an arrow, a tab is that box with an underline, and links such as History, All decisions and Open on GitHub are drawn as buttons. A Backlog of eight tickets shows eight filled buttons, so none of them stands out.

Success: the owner can say what a control will do before clicking it, and finds the main action on a screen without searching.

## Non-goals

- New colours, fonts or icon sets. Colours still come from the theme.
- Restyling Board or Timeline by hand. Home and Triage replace them. Until then they only pick up what comes through the shared controls.
- Changing what an action does, who may do it, or which actions ask for confirmation.
- Failure even if it works: a screen that draws its own version of a control, or an action the owner can no longer find.

## Decisions

Marked (user) where the owner decided and (agent call) where the agent chose a detail.

### What each control looks like

1. (user) **Buttons are keys.** A raised box with a thicker bottom edge. Clicking a button changes something. Pressing it moves it down without moving anything around it.
2. (user) **Dropdowns are a label and a value with an arrow**, with no box: "Sort By kind ⌄". They pick a value. (user, as described on option A) Inside a form the owner fills in, such as "Pause until", a dropdown keeps a border.
3. (agent call, flagged for the owner) **Tabs join the page below them**, as drawn with the buttons the owner picked. The owner's last answer doesn't mention tabs. Tabs for machines and projects in the top bar have no page to join, so the selected one is outlined with an underline.
4. (user) **Links take you somewhere** and are words with an arrow, with no box: › inside docket, ‹ back, ↗ to the browser. (agent call) Bringing a terminal forward, such as Focus, is a button, because it acts outside docket's window.
5. (user) **Hide tickets becomes a small arrow** on the heading. (agent call) The whole heading is clickable. "Show 14 more" is the same idea and gets a down arrow.
6. (agent call) **Choices** that should all stay visible, such as List's sort and status filters, are one sunken track with the chosen ones raised.
7. (agent call) **Icon tools** have no box until the pointer or keyboard reaches them. Each has a tooltip and the same words for screen readers.
8. (agent call) **Results**, such as "Approved" or "Mergeable", are not controls. They have no edge, no pointer and no hover, as decided in docket-xg4.15.

### Fewer buttons

9. (user) A row or card shows one button with words, and the rest goes behind "⋯".
10. (user) That button is not filled when it repeats down a list. (agent call) A pane has at most one filled button. A list, such as Backlog, has none.
11. (agent call) "⋯" is offered only when it has something in it. Actions that can't apply are left out. An action that applies but is refused right now is shown dimmed, with the reason. Actions that close or remove something come last, in red, after a line.
12. (agent call) Anything that asks for confirmation today still does, in the same place.
13. (agent call) Triage's strip keeps the arrows, Do first, Pause and "⋯" as approved. It acts on one selected card, so it is not a row.

| Where | Button | Behind "⋯" |
| --- | --- | --- |
| Backlog ticket | Approve, or Use epic approval | Approve on its own, Keep in Backlog, Close as stale, Copy number |
| Backlog epic | Bring back epic | the epic's other actions |
| Question | Accept (filled) | Ask for more evidence, Not now |
| Written-answer question | Send answer (dimmed until you type) | Ask for more evidence, Not now |
| Question, once you type | Send answer (filled) | Accept the recommendation, Ask for more evidence, Not now |
| Pull request | Approve (filled) | Send back |
| Pull request with blockers | Send back (filled) | Approve, dimmed with the reason |
| Your step | Done (filled) | Done with a result, Cannot do |
| Results to review | Accept (filled) | Accept and next, Send back |
| Results, once you have commented | Send back with your comments (filled) | Accept, Accept and next |
| Open ticket, not approved | Approve (filled) | Move to Backlog, Do first, Pause |
| Open ticket, approved | Do first, not filled | Pause, Remove approval, Move to Backlog |
| Work approvals row | Approve | Move to Backlog |
| Home card | the terminal icon only | none |
| Home epic | none | Move to Backlog, Close epic |

   Do first and Pause appear once Triage has built them. Until then an approved open ticket has only "⋯".
14. (user) Chat becomes an icon beside "⋯" on every card that has it. (agent call) If a chat can't be opened, the card says so in words, with "Try again", as it does now.
15. (agent call, flagged for the owner) This changes one part of the Triage pack: on a ticket's own page, Pause goes behind "⋯" and is not beside Approval. The Approval dropdown goes, because it held actions and not a value.
16. (agent call) Choosing between options on a question, and Save and Discard in settings, keep their buttons. Those are the answer itself, or the end of a form.

### Reading and reaching

17. (agent call, flagged for the owner) Text stays at 4.5:1 or better on every fill. A button's bottom edge, a form dropdown's border and the selected tab's outline are at least 3:1 against what is around them. A button's sides may be fainter. That relaxes docket-xg4.15, which asked for 3:1 all the way round and made every button read as an outlined box.
18. (agent call) No kind of control is told apart by colour alone. A greyscale picture still shows which is which.
19. (agent call) Everything works from the keyboard. Tab goes to a row's button and then its "⋯". Enter or the down arrow opens the menu, arrows move, Escape closes it and returns to "⋯". Shortcuts that exist today keep working.
20. (agent call) Sizes stay about as they are: a control is 30 to 32 px high and an icon tool is at least 30 px square.

### Order

21. (agent call) The shared controls change first, in one build, so Home and Triage get the new look by using them. Then the rows and cards, screen by screen. Home and Triage never wait for this work. If a page is built first, it changes when the shared controls do.
22. (agent call) Another machine's tab uses the same controls and the same table.

## Checks

1. In greyscale pictures of Home, Triage, Backlog, List, Graph, the Review desk and project settings, someone who hasn't read this names each control's kind correctly.
2. No pane shows more than one filled button, and no row or card shows more than one button with words, apart from decisions 13 and 16. Baseline: Backlog with eight tickets shows eight filled buttons.
3. Every action reachable today can still be reached, with the mouse and with the keyboard. Checked against a list of today's actions made before the change.
4. Approve in Backlog and in Work approvals still takes one click.
5. Pressing, hovering or focusing a control moves nothing else on the screen.
6. The contrast minimums in decision 17 hold for the default, a light and a low-contrast theme.
7. A screen that draws its own button, dropdown, tab or link instead of the shared one fails a test.
8. From outside docket: after a normal day with it, the owner says whether they had to look for an action.

## Verification plan

- Test seams: the shared control functions (existing tests), theme contrast tests (existing), and the window's simulated-input tests for menus and keyboard (existing). New: the list of today's actions, made first and checked at the end.
- Before and after pictures of each screen, at normal and narrow widths, light and dark, with a greyscale copy.

## Ask-first boundaries

- Moving an action that is not in the table behind "⋯".
- Removing an action, or adding a confirmation.
- Any new colour, or changing a screen's layout beyond what fewer buttons frees up.
- Changing Home or Triage beyond decision 15.

## Left to the builder

- Exact shades and the depth of a button, close to the mockup.
- How the shared control code is split up.
- Icons in menus, from the set docket already has.
