## Summary

Tickets: docket-q90

Design: docket-q90 docket-q-74bbb1bf4ff6e7c3 e8940eb2c7d2a49831bbf1610cf1d8c49b3d23c29c4de9e016a2b49ba210c043 Layout B

Visual change: docket-q90/full-658: narrow, a waiting ticket with a complete proposal: the card shows what it is for, why now, what it touches and leaves alone (two shaded boxes), how to check and the risk, above Approve and Move to Backlog.

Visual change: docket-q90/full-1198: the same, wide split.

Visual change: docket-q90/risk-658: narrow, a long risk section: all four paragraphs are shown before the buttons, inside the queue scroll area.

Visual change: docket-q90/risk-1198: the same, wide split.

Visual change: docket-q90/mix-658: narrow, one incomplete and one complete proposal: the incomplete card says Not ready, names the missing sections in red and offers only Move to Backlog; Approve all ready counts only the complete one.

Visual change: docket-q90/mix-1198: the same, wide split.

Visual change: docket-q90/new-658: narrow, a New ticket: the same proposal card before its actions.

Visual change: docket-q90/new-1198: the same, wide split.

On Work approvals, each waiting ticket now shows its whole proposal before you approve it, in the layout you picked ("Layout B"). You no longer approve from a title alone.

```diff
 waiting card (New and legacy tickets)
-  title, age, Approve / Move to Backlog
+  title, age
+  For you · Why now
+  Touches | Leaves alone      (two shaded boxes, bullets kept)
+  How to check · Risk or cost · Visual change
+  Approve / Move to Backlog
 incomplete proposal
+  "Not ready", the missing sections named in red, Move to Backlog only
 Approve all ready
-  counted every waiting ticket
+  counts and previews only complete proposals; a separate not-ready count
```

Approval is still refused under lock if the ticket changed after you read it.

## Try it

After this is installed: open Work approvals with a ticket waiting (docket-icl and docket-dpw are waiting now). Read the card; the risk should be fully visible above the buttons, scrolling with the list. A ticket with missing sections shows Not ready and cannot be approved.

## Evidence

Captured: eeeefc11849af2fe92570869cc8eb4d13b2c4b0b 346a017a53d1797e4de36f6a744a94d2a510b09d

Offscreen renders with made-up tickets, cropped to the card. "Before" is the same data on the code before this change.

| Change | Before | After |
| --- | --- | --- |
| docket-q90/full-658 | ![before](https://github.com/rpmessner/docket/blob/bac0e4e441fb77d7034f7b3b7aa4253e1aef4946/docket-q90/full-658/built-before.png?raw=true) | ![after](https://github.com/rpmessner/docket/blob/bac0e4e441fb77d7034f7b3b7aa4253e1aef4946/docket-q90/full-658/built-after.png?raw=true) |
| docket-q90/full-1198 | ![before](https://github.com/rpmessner/docket/blob/bac0e4e441fb77d7034f7b3b7aa4253e1aef4946/docket-q90/full-1198/built-before.png?raw=true) | ![after](https://github.com/rpmessner/docket/blob/bac0e4e441fb77d7034f7b3b7aa4253e1aef4946/docket-q90/full-1198/built-after.png?raw=true) |
| docket-q90/risk-658 | ![before](https://github.com/rpmessner/docket/blob/bac0e4e441fb77d7034f7b3b7aa4253e1aef4946/docket-q90/risk-658/built-before.png?raw=true) | ![after](https://github.com/rpmessner/docket/blob/bac0e4e441fb77d7034f7b3b7aa4253e1aef4946/docket-q90/risk-658/built-after.png?raw=true) |
| docket-q90/risk-1198 | ![before](https://github.com/rpmessner/docket/blob/bac0e4e441fb77d7034f7b3b7aa4253e1aef4946/docket-q90/risk-1198/built-before.png?raw=true) | ![after](https://github.com/rpmessner/docket/blob/bac0e4e441fb77d7034f7b3b7aa4253e1aef4946/docket-q90/risk-1198/built-after.png?raw=true) |
| docket-q90/mix-658 | ![before](https://github.com/rpmessner/docket/blob/bac0e4e441fb77d7034f7b3b7aa4253e1aef4946/docket-q90/mix-658/built-before.png?raw=true) | ![after](https://github.com/rpmessner/docket/blob/bac0e4e441fb77d7034f7b3b7aa4253e1aef4946/docket-q90/mix-658/built-after.png?raw=true) |
| docket-q90/mix-1198 | ![before](https://github.com/rpmessner/docket/blob/bac0e4e441fb77d7034f7b3b7aa4253e1aef4946/docket-q90/mix-1198/built-before.png?raw=true) | ![after](https://github.com/rpmessner/docket/blob/bac0e4e441fb77d7034f7b3b7aa4253e1aef4946/docket-q90/mix-1198/built-after.png?raw=true) |
| docket-q90/new-658 | ![before](https://github.com/rpmessner/docket/blob/bac0e4e441fb77d7034f7b3b7aa4253e1aef4946/docket-q90/new-658/built-before.png?raw=true) | ![after](https://github.com/rpmessner/docket/blob/bac0e4e441fb77d7034f7b3b7aa4253e1aef4946/docket-q90/new-658/built-after.png?raw=true) |
| docket-q90/new-1198 | ![before](https://github.com/rpmessner/docket/blob/bac0e4e441fb77d7034f7b3b7aa4253e1aef4946/docket-q90/new-1198/built-before.png?raw=true) | ![after](https://github.com/rpmessner/docket/blob/bac0e4e441fb77d7034f7b3b7aa4253e1aef4946/docket-q90/new-1198/built-after.png?raw=true) |

- Tests cover section order, named gaps, no Approve on an incomplete card, Approve all ready marking only complete tickets, an edit made behind your back refusing approval (single and batch), repair and reload, scrolling to both actions in a short window, parking and Undo.
- `scripts/gate.sh` exited 0 at the code of this head (the last commit adds only the briefs, reports and ticket record).

**Different from the picture you picked:** cards are 3 to 5 px taller; one risk line wraps a word earlier at the narrow width; bullets are smaller dots; the scope boxes' shading differs slightly; the bulk button is slightly narrower.

**Not verified:** not tried in your real window or with real approvals. The pictures were rendered before the last merges of the integration branch (which restyled the Decisions tabs above the card) and not re-rendered; the card itself is unchanged by those merges.

## Merge Danger

**Door:** two-way

**Blast Radius:** small

The Work approvals waiting cards. Tickets with incomplete proposals can no longer be approved from the window until their sections are filled in; about two dozen older tickets are in that state.

🤖 Generated with [Claude Code](https://claude.com/claude-code)
