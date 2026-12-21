## Summary

Tickets: docket-79v.2

Design: docket-79v.2 docket-q-1155ac1c0aab18a9 5a94195915f58abf741efdce17c964f82b6e28fc34a6947036896694d620edeb Group

Visual change: docket-79v.2/own-request-658: Work approvals gains a "Started from your message" group above Approved, with each ticket's quote, who filed it and when, and Undo.

Visual change: docket-79v.2/own-request-1198: the same group in the wide window; long quotes wrap.

A ticket filed from your own message can start approved. You chose this in the process check (question docket-q-b7a29bbe65677737, the narrow version) and picked the Group design.

```diff
 filing
+  docket new 'TITLE' --body "$proposal" --owner-request 'your message, exactly'
+    at creation only; one new ticket; never an epic; needs a complete proposal and a Herdr terminal
+    refused on update, on an existing ticket, on import, and without a quote
 the approval
+  recorded once, outside the ticket: the quote, the filing terminal, the time; never edited, kept after Undo
+  its source is "from your message" (go.by = owner_request), never your own click
+  a ticket file that claims this source without the matching record is not approved
 pickup
+  waits 30 seconds before a build may start ("Starts in N s" on the row)
+  `docket ready --go --json` and `docket stalled --json` report that wait as waiting_for_undo, not stalled
 Work approvals
+  group "Started from your message" above Approved: title, your quote, filed by, when, state, Undo
+  Undo parks the ticket in Backlog and keeps the record; locked with a reason once a build starts or its state is unknown
+  approving it again later is an ordinary approval by you; the quote is not replayed
```

**What you are trusting.** Docket cannot verify that you typed the quoted words. The shell guard in dotfiles limits which session may use the form: only a live session labelled as your chat session, in its own main checkout; coordinators, builds and unknown sessions are refused (live on this machine, dotfiles pull request 98). Your checks are the quote in this group and your Approve on the pull request.

**It does nothing yet.** No session with that label exists (skills sk-rep), so nobody can use the form today, including the coordinator you talk to.

## Try it

After this is installed, nothing changes in your window until a chat session of that kind exists. Then: ask it for a small fix, and look in Decisions → Work approvals for the new group with your words quoted and "Starts in N s"; press Undo and find the ticket in Backlog.

## Evidence


Captured: de5541ade87c1607f078f84856a073697b4974ba 4704377d2248dcfba43c0fdfae1371518be0361b

Offscreen renders with made-up tickets: thirty approved, of which three were started from a message (one building, Undo locked) and one more was undone (the receipt at the top). Before is the same day as ordinary approved rows.

- Every other route to this approval was tried in a scratch store and refused: `update --owner-request`, `go` and `triage` without the owner flag, body and label edits, a quote pasted into the ticket file, and frontmatter claiming the source.
- The lifecycle is a declared state table; a test compares all 30 state and event pairs with an independent list of the seven allowed.
- The 30 seconds use an injected clock: one nanosecond before the deadline, the deadline, and a clock set backwards.
- `docket stalled --json` during the wait reported `stalled` before a fix made during review; now `waiting_for_undo`, with the footer count unchanged and no Stuck row. Each state is pinned by a CLI test.
- `docket guard paths --json` still has exactly its eight keys; `ready` and `pull show` gain no keys.
- The new rows are in the row size test (no movement on hover or focus) and Tab reaches Undo.
- `scripts/gate.sh` exited 0.

**Different from the picture:** some made-up titles and line breaks differ from the mockup. Rows older than 30 seconds show "Waiting for a slot" as pictured; the countdown appears only in the first 30 seconds and is not in these captures.

**Not verified:** the guard and this change have each been tested alone, never together with a real chat session. Not tried in your real window. The Mac's guard is current only after dotfiles is pulled there; do not install this on the Mac before that.

## Merge Danger

**Door:** two-way

**Blast Radius:** approval

This adds a second way for work to become approved. Until the chat session role exists the guard refuses the form for everyone, so merging changes nothing in practice. If the guard were ever removed or bypassed, an agent in a Herdr terminal could approve one new ticket per command with a quote of its own writing; it would show in the new group, and a pull request would still need your Approve.

🤖 Generated with [Claude Code](https://claude.com/claude-code)
