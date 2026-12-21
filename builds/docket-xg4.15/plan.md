# One visual system (docket-xg4.15)

## Goal
Every button, pill, count, ticket ID and status mark in the window comes from one small set of shared styles that meet contrast minimums and never rely on colour alone.

## Why
The design critique of 2026-12-17 (findings F11, F13, F14, F19) found the window looks assembled from separate prototypes: three button styles in one row, receipts that look clickable, faint grey text and borders, statuses told apart only by colour, seven count formats and four ticket-ID styles. The owner wants one consistent system the other critique tickets build on. Success: a screen can be read by someone who is colour-blind or on a dim display, and nothing that can't be clicked looks like it can.

## Non-goals
- No new palette or theme. Colours still come from the Omarchy theme; this spec sets roles and minimums, not hues.
- No layout changes beyond what a style swap forces. Moving things is the other critique tickets' job.
- No behaviour changes: a control that can be clicked today still can, and the reverse.
- Failure even if it works: a screen that gets a new one-off style for a case the five rules already cover.

## Decisions
1. **Three kinds of button (owner).** Primary (filled with the accent), Secondary (surface fill with a visible border) and Status (a pill with no hover, no pointer and no focus stop). Receipts such as "Sent back" and "Approved on Local" become Status. Every interactive control goes through the window's shared control helper; tabs, links, sort, tool and menu controls keep their existing kinds there.
2. **Contrast minimums (owner).** In both dark and light themes: all text at least 4.5:1 against every fill it sits on, not only the window background and card surface (also wells, selected rows, tinted pills and the footer); input borders, button borders and the selected tab's marker at least 3:1 against their neighbours. Today muted text is already derived to reach 4.5:1 on background and surface; the gap is the other fills and the control edges. Theme tests assert the minimums for the default, a light and a low-contrast theme.
3. **Colour is never alone (owner).** Each status shown by colour also has a shape or a word:
   - Blocked and Ready marks differ in shape, not just hue (List, Board, Graph nodes).
   - Graph blocker edges: open is solid, closed is dashed.
   - All projects pull request cards show their status as a word beside the colour bar.
4. **Two count forms (owner).** Something waiting on the owner: the tinted pill, shown only when the count is above zero. A plain total: muted text in brackets, "Backlog (2)", as picked for Answered (docket-q-06c126b3f03b2a63). No other count formats; separators between facts are " · ".
5. **One word, one ID style (owner).** Captured images are "pictures" everywhere in the window. Ticket IDs are monospace in one size everywhere; accent coloured when clicking opens the ticket, muted when not.
6. **Order of work (agent call).** The shared styles and their tests land first as one change, with before and after pictures of every screen affected and no new looks beyond the five rules. Each critique ticket that touches the same element then uses them. Pictures of the shared-style change go to the owner as a design question before it builds.

## Acceptance checks
- Window tests: every clickable element is built by the shared control helper; no Status pill is focusable or has a pointer.
- Theme tests: the contrast minimums in decision 2 hold for every fill, in the default, a light and a low-contrast theme. Baseline: today's tests cover background and surface only.
- A greyscale capture of List, Board, Graph and All projects still tells Blocked from Ready and open from closed blockers.
- A text search of the window's strings finds no "screenshots" and no count format outside the two in decision 4.
- From outside the code: the owner picks the pictured shared-style change before it builds.

## Verification plan
Window input tests through real rendering for decisions 1, 3 and 5; theme unit tests for decision 2; whole-window captures (made-up data, 658 and 1198, dark and light) before and after, plus greyscale copies for decision 3.

## Ask-first boundaries
- Any new colour, font or icon set.
- Changing whether something is clickable.
- Touching a screen the critique didn't capture.

## Left to the builder
The exact shapes for Blocked and Ready marks (shown as options in the design question), the dash pattern, and how the helper is split.
