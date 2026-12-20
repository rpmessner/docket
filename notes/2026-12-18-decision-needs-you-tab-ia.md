# Decision: one "needs you" tab replaces the decisions strip (docket-d9w)

Information architecture outline for docket-d9w, run with the owner in docket-chat. Input to the design round: every variant must satisfy this structure; the variants explore layout and the tab's name.

Owner answers: docket-q-87b607c851f2ba9b (B), docket-q-1d6b2a33924dd296 (yes to all six).

## Audit: the decisions strip today

Read from the window code on the work branch (feat/docket-dnc.37.3-split-desk, aac3ae3a).

| Tab | Holds | Kind |
| --- | --- | --- |
| Inbox | messages and notices; folders Inbox, Saved, Dismissed; count = unread | read |
| Questions | open questions | decide |
| Your steps | owner-only actions | do |
| Pull requests | Approve on the current head | decide |
| Work approvals | tickets awaiting Go, plus approved and held | decide (only "awaiting") |
| Answered | answered questions | archive |

Problems: six places to check for one question ("what needs me?"); two archive styles (a tab, and folders inside Inbox); Work approvals mixes open items with history.

## Structure

```
Ticket tabs: Board · List · Graph · Timeline · Backlog      [Hide decisions]
Decisions panel: ONE tab  (name chosen in the design round; working name "Needs you")
  Filters (top):  Open (default) · Done · Saved · Dismissed      + kind filter
  Open view:
    Pull requests      oldest first
    Questions          oldest first
    Your steps         oldest first
    Go approvals       oldest first   (awaiting Go only)
    To read            quieter section: unread and read messages
  Toggle: grouped by kind  <->  one list by age
```

## Decisions

1. Scope: one tab for everything that needs you (pull requests, questions, steps, Go approvals, messages), filterable by kind. The six-tab strip goes away.
2. Name: the design round offers a name with each layout, starting from "Needs you" ("Dashboard" suggests charts).
3. Order: grouped by kind in the fixed order above, oldest first in each group; a toggle flattens to one list by age.
4. Messages: a quieter "To read" section at the bottom of the same tab, not mixed with decisions and not counted in the tab's number.
5. Archive: filters at the top: Done (answered questions, approved or held work, finished steps), Saved and Dismissed (messages). The default view is open items only.
6. Count on the tab: decisions only (pull requests + questions + steps + awaiting Go), the same number the macOS badge (docket-el0) shows. Unread messages show as a small dot, not in the number.
7. Projects: covers the chosen project, or all projects under All projects, each item showing its project, as the strip does now.

## Labels (owner vocabulary)

"Needs you" (working tab name), "To read", "Done", "Saved", "Dismissed", "Go approvals" (was "Work approvals"), "Pull requests", "Questions", "Your steps".

## Checks for the design round and the build

- Findability: every item the old six tabs showed is reachable in at most two clicks (tab, then filter).
- Every action from the old tabs (answer, Go, Approve, step outcome, save, dismiss, bring back) still works from the new tab.
- The tab's count equals pull requests + questions + steps + awaiting Go across the shown projects, and matches the macOS badge.
- Each variant states its empty, loading, partial (one project unreadable), error and success states and their copy.
