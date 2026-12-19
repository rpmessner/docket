# Where withdrawn questions live (docket-xg4.19)

## Goal
Withdrawn questions leave the Questions queue and appear in Answered as compact past decisions, so an empty queue looks empty.

## Why
The design critique of 2026-12-17 (F6) found withdrawn question cards at full weight under "Nothing is waiting on you", complete with Recommended and evidence. The empty queue read as live questions. Withdrawn is a final state, and the owner should never think a withdrawn card still needs them. Success: Questions shows only what is still open, and a withdrawn question can still be found among past decisions.

## Non-goals
- No change to how questions are withdrawn, reopened or stored.
- No change to waiting cards or to answered cards.
- No new tab.
- Failure even if it works: a withdrawn card in Questions, or a withdrawn card in Answered that looks like one still waiting.

## Decisions
1. **Out of Questions (owner).** Withdrawn questions no longer appear in the Questions queue. They appear in Answered, marked with a muted "Withdrawn" Status pill (visual system decision 1: not clickable).
2. **Compact (owner).** In Answered, a withdrawn card shows its title, its ticket and when it was withdrawn. Options, Recommended and evidence show only when the card is expanded.
3. **Waiting for evidence stays (owner).** "Waiting for evidence" stays in Questions, below the waiting cards, because it is still open.
4. **A filter, not a tab (owner).** Answered keeps its name and gains a "Withdrawn" filter beside All, No merges, Multiple choice, Approvals, Written answers and Merge approvals.
5. **Where withdrawn shows (agent call).** In All, withdrawn cards sit in date order among answered ones. The Withdrawn filter shows only withdrawn cards. "No merges" includes withdrawn non-merge questions. The Answered count keeps counting answered questions only, so it is unchanged.
6. **No new actions (agent call).** Withdrawn cards have no actions today, and none are added. "Change answer" stays on answered cards only.

## UI states and copy
- Questions, nothing open: "Nothing is waiting on you. See Answered for past decisions." and nothing below it.
- Questions with waiting-for-evidence items: the waiting cards, then "Waiting for evidence".
- Answered, collapsed withdrawn card: title · ticket ID · "Withdrawn" pill · "Withdrawn Dec 17".
- Answered, expanded: the full card at muted weight, with Recommended shown neutral, not accent.
- Withdrawn filter with none: "Nothing withdrawn."

## Acceptance checks
- A window test with one open, one answered and one withdrawn question: Questions shows only the open one; Answered All shows the answered and the withdrawn; the Withdrawn filter shows only the withdrawn. Baseline: today the withdrawn card shows in Questions.
- A collapsed withdrawn card shows no options, Recommended or evidence; expanding shows them.
- The Answered count is unchanged by a withdrawn question.
- From outside the code: the owner picks the pictured compact card and expanded card before they build.

## Verification plan
Window input tests through real rendering for the three placements, the filter and expand. Before and after captures (made-up data, 658 and 1198 wide, dark and light) of Questions with nothing open and Answered with a withdrawn card.

## Ask-first boundaries
- Changing question states or storage.
- Moving "Waiting for evidence".
- Removing or renaming existing Answered filters.

## Left to the builder
How expand is shown, and the date format beyond "Withdrawn Dec 17". The look of the compact and expanded card comes to the owner as picture options.
