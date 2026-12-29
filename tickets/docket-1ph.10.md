---
id: docket-1ph.10
title: "Project tab shows ! but its tooltip never says why, and the warning points at a Questions tab that is gone"
type: bug
status: closed
priority: 2
parent: docket-1ph
blocked_by: []
related: []
supersedes: []
discovered_from: null
labels: ["design"]
created: 2026-12-21
closed: 2026-12-24
close_reason: "merged #554 as 067eeed20c4f2e95be18a7e0c5512af2697582a7"
stage: "end"
---

## For you
When a project tab shows the red !, hovering it tells you what is wrong and where to fix it, in terms of the screens the window has now.

## How to check
Make an answer notice fail for a project (answer a question while the coordinator terminal changes status). The project tab shows !. Hovering it shows the warning sentence, not only the coordinator line. The sentence names a control you can actually reach from the Review desk, and following it clears the !.

## Visual change
Yes

## Details
Found from owner chat, 2026-12-21 11:20 EST, window at 87e8c8a9.

- The owner saw ! on the docket tab. The tooltip read only "docket / Coordinator: docket · t5cg (role=coordinator)" (his capture, not kept in the repo).
- `docket ui state` at the same time: `coordinator_warnings` = "Answers waiting for docket: 1. Choose Resend in Questions." and `undelivered_answers` = 1. Cause: the notice for docket-q-60fb2d70a147e9b6 failed at 11:05:27 EST with "terminal status changed".
- `repo_button` in `crates/docket-window/src/view.rs` builds the tooltip from `connection_text(root, true)`; with `detail` true that function drops the warning, so the ! and its reason are never shown together.
- The warning wording in `warning_text` (`crates/docket-window/src/wake.rs`) still says "Choose Resend in Questions" and "Check Go" / "Check Work approvals". Since pull request 494 the right-hand panel is the Review desk with a History view, so those names may no longer match anything on screen. The fix should check every sentence in `warning_text` against the current screens.
- Related: docket-krs (pull request card shows undelivered approvals).

## Notes
- 2026-12-21 user: Owner, 2026-12-21, after finding the Resend button only by being told to open History: "those types of thing shouldn't be hidden like that, there's zero discoverability on a problem like this". Scope instruction for the design round: a failed delivery (an answer, approval or Go mark that did not reach the coordinator) is itself something that needs him. It must appear where he already looks, with its fix one click away: as an item on the Review desk and in its count, not only as a ! on the tab, a footer sentence and a button on a card inside History. While one exists the desk must not say "Nothing is waiting on you." (owner-chat reading of his words: the tooltip fix alone does not answer this).
