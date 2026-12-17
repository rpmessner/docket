## Summary

Tickets: docket-tc8

Design: None: nothing a user sees changes.

Start and Focus on a project's coordinator line now work with the pair of sessions the skills launcher starts (skills pull request 140): the coordinator and the owner's chat, in tabs named by role. Focus lands on the chat.

```text
local Start         coordinator-start --pair --focus
local Focus         coordinator-start --pair --focus --expect <live coordinator>
                    chat missing -> started beside it, then focused
                    chat start fails or reply incomplete -> focus the coordinator, show why
remote Start/Resume/Fresh   paired headless reply; both roles and addresses checked against Herdr
remote Focus        show machine/<chat> here; chat gone -> show the coordinator, with a warning
notices             still only to the coordinator, never the chat
```

After scoped coordinators (pull request 276): chat pairing is for the repo coordinator only; a chat session is never a coordinator candidate or notice destination in any scope. Pairing a chat with a coordinator scoped to an initiative is not decided here.

The remote coordinator record carries an optional chat address, included in the reviewed version so a changed or vanished chat is noticed. No new remote action: starting a missing chat on another machine is a follow-up ticket.

## Try it

After the merge and install here:

1. On a project with neither session running, press **Start coordinator**: you land in a tab named **chat**, with **coordinator** beside it.
2. Close only the chat tab, then press **Focus**: chat reopens and takes focus; no second coordinator starts.
3. On work_mac's tab (after the Mac has pulled skills and this change): **Start**, then **Focus** shows that machine's chat here. With its chat closed, refresh and Focus: the warning, and its coordinator here.

## Evidence

- Before: the local coordinator test found no chat launched; remote Start was refused for the paired reply; remote Focus picked the coordinator (`work_mac/t7`) instead of the chat (`work_mac/t8`).
- After: all pass. New tests cover a ready notice going to the coordinator and not the chat, fallback focus with a visible reason on a failed or incomplete reply, and on the remote side a mismatched chat, duplicate requests, a lost chat, a stale review and global scope.
- `scripts/gate.sh` exited 0 (983 Rust tests).
- Real tab names and focus across machines are the owner's trial; no live sessions were started.

## Merge Danger

**Door:** two-way

**Blast Radius:** coordinator Start and Focus, local and remote

🤖 Generated with [Claude Code](https://claude.com/claude-code)
