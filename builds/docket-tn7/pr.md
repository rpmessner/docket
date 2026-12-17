## Summary

Tickets: docket-tn7

Design: docket-tn7 docket-q-8ea5a646d4819f57 2418ecd927545a07df8e19f2a43b81c09f5a5f604f3ccd2a805b02675e1d9226 Inline

"Chat about this" starts an agent chat briefed on one ticket, in the repo's Herdr space, and focuses it. It sits in the action row of the reader, a question, a step and a pull request card, on Local and on far projects. Once a chat exists the button reads "Open chat" with Live or Idle and goes to the same chat; a double press never starts two.

```text
press Chat about this
  chat for this ticket live?  -> focus it
  else -> coordinator-start <repo> --issue <ticket> --headless --json   (skills sk-s2a)
            ok      -> label role=issue-chat ticket=<id>; focus
            refused -> "Chat didn't start. …" + Retry chat
far project -> reviewed issue_chat operation on that machine; focus only on its confirmed receipt
```

An issue chat is never counted as a build: capacity, stale claims, ready pickup and stalled counts skip `role=issue-chat`, as they skip scratch terminals.

Visual change: docket-tn7/reader-658: Chat about this between Not decided and Move to Backlog in the reader
Visual change: docket-tn7/reader-1198: Open chat with a green Live on the reader's status line
Visual change: docket-tn7/question-1198: Chat about this beside Accept on a question card
Visual change: docket-tn7/step-1198: Open chat with a teal Idle beside Cannot do on a step card
Visual change: docket-tn7/pull-1198: Chat about this before Send back on a pull request card
Visual change: docket-tn7/starting-658: the shared Starting chat… busy button while it starts
Visual change: docket-tn7/failed-658: Retry chat in the same place, with the red Herdr recovery message below

## Try it

In the reader, open any ticket and press Chat about this. Until the skills launcher (sk-s2a) is installed it shows the failure line and Retry chat and starts nothing; after that, a chat opens in the repo's space and the button becomes Open chat · Live.

## Evidence

Captured: 8231333585d7a0eda8b82ee639f8e8f96e7611d2 d52c6fe0c66f33ed189c05cc8872c4d50b8ccfb9

- Each of the seven after captures matches the picked Inline picture byte for byte; befores are today's code on the same base.
- Test-first: a working issue chat counted as building; the far action accepted a stale version. Now covered for check, stale claim, ready, stalled and global and repo capacity, one chat per ticket under a double press, Herdr offline, and far receipts.
- `scripts/gate.sh` exited 0 on the merged head.
- Not verified: a real chat start, which needs sk-s2a.

## Merge Danger

**Door:** two-way

**Blast Radius:** action rows, build counts

Until sk-s2a ships, the button fails closed with a clear message. Far chats need the far docket to have this change too; an older far peer refuses and nothing starts.

🤖 Generated with [Claude Code](https://claude.com/claude-code)
