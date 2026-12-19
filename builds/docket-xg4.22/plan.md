# Timeline: aligned titles, one header line, three day states (docket-xg4.22)

## Goal
Timeline titles all start at the same x, the header is one line, and day cells use three filled states plus one event dot.

## Why
The design critique of 2026-12-17 (F17) found approval text of varying width before each title, so titles shift right; four header lines before the first ticket; and five day-cell states told apart by 1–2px edge strokes. Success: the owner can scan titles straight down and read each day at a glance.

## Non-goals
- No change to which tickets Timeline shows, their order, or the date range.
- No change to what counts as a commit, idle day, or event.
- Failure even if it works: losing which day a ticket was created, changed status, or got a note.

## Decisions
1. **Approval on line two (owner).** The approval text ("Approved", "Approved via docket-2ht") moves to the second line beside the ticket ID and status. Every title starts at the same x.
2. **One header line (owner).** The header is the legend only. The "¹ One commit…" explanation moves into the hover tip on "¹".
3. **Three day states plus a dot (owner).** Day cells are filled: Commit, Idle, or No activity. Created, Status since and Last note become one small dot on that day; the day's hover tip names which. The legend shows the three fills and the dot.
4. **Contrast (agent call).** The three fills and the dot meet 3:1 against their neighbors and the row background in dark and light.

## UI states and copy
- Legend: "Commit", "Idle", "No activity", "• Event".
- Day tip: date, the state, and any events ("Created", "Status since", "Last note").
- Row: line 1 title; line 2 ID, status, approval.

## Acceptance checks
- A window test with rows approved plainly and via an epic: every title's left edge is equal. Baseline: today the "via" row's title sits about 90px right.
- The header above the first row is one line at 658 and 1198.
- A day with a commit and a note shows the Commit fill and a dot; its tip names both.
- From outside the code: the owner picks the pictured Timeline before it builds.

## Verification plan
Window tests through real rendering for alignment, header height and day tips. Before and after captures (made-up data, 658 and 1198, dark and light).

## Ask-first boundaries
- Changing which events count or dropping any event kind.
- Changing the date range or row order.

## Left to the builder
Exact fills and dot size within the kit palette; the pictured Timeline comes to the owner as options.
