## Summary

Tickets: docket-4kb.10

Design: docket-4kb.10 docket-q-d3822af040f38a52 7d5dd5aefe20fa53d2fb8ad8f4d8309e88e14957a6faf5270ebc34b2abf35cd4 Ledger

Visual change: docket-4kb.10/go-narrow: Work approvals in the narrowest Decisions pane: one receipt strip, then Needs your decision, one Approved heading, Waiting on you with links, In hand as quiet one-line rows, and Stuck in red.

Visual change: docket-4kb.10/go-658: the same in the narrow window.

Visual change: docket-4kb.10/go-1198: the same in the wide split.

Work approvals is rebuilt as your pick, "Ledger", grouped by who acts next. Your notes today, each of which this answers: "that whole stalled section could use a redesign … the whole work approvals section"; "the show button is a jump link, but it looks like a dropdown"; "why am I even getting these if there's no design yet"; "we have multiple 'undo' buttons … and they have different stylings"; "a double 'approved' header and that jump link sucks".

```diff
 Decisions → Work approvals
-  receipts in two places, each with its own style of Undo
+  one strip at the top; each action is a row with the same Undo; up to five, each undoing only itself
-  an "Approved N" bar with a Show control, then an "Approved N" section
+  one Approved heading with its count
-  every approved ticket as a full card; a red "Needs design approval" box even with no options to pick
+  Needs your decision: new tickets (Approve, Keep in Backlog) and finished epics (Close epic)
+  Waiting on you: one row each, with a link to the question, options, step or pull request
+  In hand: one quiet line each (Building, Held, Waiting for a slot, Mockups being prepared / not started), opens in place
+  "17 waiting on docket-…": tickets blocked by another approved ticket, as one line that opens
+  Stuck · nobody on it: the only red group, with the reason and Remove Go / Move to Backlog
```

A design ticket with no mockups yet is a quiet In hand line. "Needs design approval" shows only under Waiting on you, when there are options, with "View options". The grouping comes from docket's existing classification of approved work; the command line's output is unchanged.

The Backlog tab's receipt changes too, so every Undo in the window is the same control: its bare text with a filled Undo becomes the same quiet strip.

## Try it

After this is installed: Decisions → Work approvals. Expand an In hand row: it opens in place. Follow a Waiting on you link. Approve one new ticket and keep another in Backlog, then Undo the first: the second stays kept.

## Evidence

Captured: 604496354c97b0652ff5667eef25360787e9fac1 da45a1db9799ea8a6ac0ad1ff7f726c9833fe4fe

Offscreen renders of the whole window with made-up tickets: three new, one finished epic, thirty approved (four waiting on the owner, twenty-four in hand, two stuck), two receipts.

| Change | Before | After |
| --- | --- | --- |
| docket-4kb.10/go-narrow | ![before](https://github.com/rpmessner/docket/blob/35b611b7fbcf70e01b7015623679795f6825586d/docket-4kb.10/go-narrow/built-before.png?raw=true) | ![after](https://github.com/rpmessner/docket/blob/35b611b7fbcf70e01b7015623679795f6825586d/docket-4kb.10/go-narrow/built-after.png?raw=true) |
| docket-4kb.10/go-658 | ![before](https://github.com/rpmessner/docket/blob/35b611b7fbcf70e01b7015623679795f6825586d/docket-4kb.10/go-658/built-before.png?raw=true) | ![after](https://github.com/rpmessner/docket/blob/35b611b7fbcf70e01b7015623679795f6825586d/docket-4kb.10/go-658/built-after.png?raw=true) |
| docket-4kb.10/go-1198 | ![before](https://github.com/rpmessner/docket/blob/35b611b7fbcf70e01b7015623679795f6825586d/docket-4kb.10/go-1198/built-before.png?raw=true) | ![after](https://github.com/rpmessner/docket/blob/35b611b7fbcf70e01b7015623679795f6825586d/docket-4kb.10/go-1198/built-after.png?raw=true) |

- Tests: one ticket of every kind lands in exactly one group and the counts add up to the Approved total; each link opens the right item; an idle design ticket is quiet and the raw stalled result is unchanged; two receipts undo independently; a receipt that drops off the strip reverts nothing; 160-character titles and the longest ticket number stay in their cells at all three widths.
- `scripts/gate.sh` exited 0 (509 window tests).

**Different from the picture you picked:**
- The window's panels, merged since the mockup, frame everything.
- In the wider pictures a row leads with its title and the number sits in the right-hand column with the actions, as the option was described; the mockup drew the number at the left there.
- The second receipt reads "Kept docket-… in Backlog", the real wording, where the mockup said "Moved … to Backlog".
- Stuck rows show docket's real reason first ("held over an hour without a wait target: …").

**Left for their own tickets:** the Undo on Timeline triage (docket-4kb.19) and on the Graph's batch approve still use their old styles.

**Not verified:** not tried in your real window, with a real pull request or with Herdr delivering.

## Merge Danger

**Door:** two-way

**Blast Radius:** medium

Work approvals is where you approve, park and undo. The actions use the same record paths as before and are tested end to end; the footer's stalled count still includes an idle design ticket that this screen now shows as quiet.

🤖 Generated with [Claude Code](https://claude.com/claude-code)
