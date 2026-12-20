# docket-d9w: four decision-tab mockups

**Recommendation: A, Needs you.** It names the job and shows all seven decisions at a glance without asking you to choose a lane, open a section, or give half the window to a reader. Choose B instead if comparing pictures and reviewing PRs in place matters more than seeing the whole queue.

These are native GPUI renders from a throwaway harness with Docket’s real theme, tabs, and controls; the surrounding header and footer are stand-ins, and the Before reconstructs the old Inbox and decision strip rather than capturing the full shipping Shell.

## What stays the same in all four

The approved IA in `notes/2026-12-18-decision-needs-you-tab-ia.md` (owner picks `docket-q-87b607c851f2ba9b` and `docket-q-1d6b2a33924dd296`) replaces **all six** decision tabs, not only Inbox and Work approvals. Decisions 1 and 5 put Answered under **Done → Questions**. Decisions 2–7 govern names, fixed Open order, the age toggle, the quieter To read section, archive filters, the count, and project scope. Nothing here proposes a change to ticket navigation or the footer.

Every option shows **7** and a separate unread dot. The fictional set has 2 pull requests, 3 questions (one pictured), 1 step, and 1 pending Go. The old **Inbox 1 + Work approvals 1 = 2** adds unread mail to pending Go, so the proposed badge does not equal that sum. It matches the old aggregate Decisions badge: `2 + 3 + 1 + 1 = 7`. The one unread message lights the dot. Work already given Go, including In hand and Stuck, lives under Done and does not raise the count. Here Done means the decision was made, not the work finished.

## Layout and critique

| Option | How you open an item | What the renders show |
| --- | --- | --- |
| **A. Needs you** | Select a row in the grouped ledger. The reader replaces the ledger, with Back to list. | Easy to scan. At 1198 px, project and date are far from their titles; pull those columns closer on wide panes. Keep scroll and focus on return. |
| **B. Review queue** | Select a row in the left queue. Read and act on the right. At 880 px the reader replaces the queue. | Strongest for a pictured question. Selection is visible, and the two choices now have equal button weight. The mail tail can extend below the fold; retain a scroll cue and the To read shortcut. |
| **C. Action board** | Select a lane card. The same reader is used for mail below the lanes. | The four kinds are easy to find; at 880 px the lanes wrap into two rows. Two-line titles fix clipping in the fixture. Empty lane space and the expectation that cards can be dragged are the costs; keep a chevron, no drag handle, and row-major focus. |
| **D. Owner desk** | Open a section, then expand a row inline. The kind filter is a shortcut to the section. | The quietest overview. Counts, lead title, and project stay visible when a section is closed. An extra disclosure makes non-lead items slower to reach; retain the open section and focus after reading. |

Kept all four. The [design pack](evidence/design-pack.md) records the rendered hierarchy, composition, typography, color, density, and affordance checks and the proposed empty, loading, partial, error, and success copy. The brand lens was not applicable. The before and wide screens use 1198 × 786; the compact light screens use 880 × 756. Done screens show the same fictional Go activity and archive across layouts.

## Where the old actions went

The table applies to **each** option using its reader or section path above. The mock buttons show placement; real writes, network actions, and rare guarded states were not added to the prototype.

| Old action | New route in A, B, C, and D |
| --- | --- |
| Inbox: read, mark unread, open ticket link, show more or less, close reader | **Open → To read → message**. B keeps the message list beside the reader when wide. Close or Back returns to the originating view; D collapses the inline reader. |
| Inbox: Save, Dismiss, Undo, and Retry | Same message reader. The receipt and Undo stay with the originating mail view; errors offer Retry next to the affected item or mailbox. |
| Saved: Move to inbox, Dismiss | **Saved → message**. |
| Dismissed: Restore | **Dismissed → message**. Existing expiry stays. |
| Work approvals: open ticket and documents, inspect proposal, Mark Go or Approve, Approve epic with eligible children, Keep in Backlog, Approve separately | **Open → Go approvals → item**. Preserve the review and confirmation details, linked records, and eligibility rules. |
| Work approvals: include blocked work, preview eligible ready work, Approve all ready | **Open → Go approvals** kind view or section controls. Keep the scope and confirmation preview; don't put bulk Go on the tab badge. |
| Work approvals: find approved, held, In hand, Blocked, Waiting on you, and Stuck work; expand dependency groups; open ticket, blocker, question, or coordinator link | **Done → Go approvals**. Preserve status names and target links. The Done filter also shows these in the All kinds view. |
| Work approvals: Remove Go, Move to Backlog, Undo, and Retry | **Done → Go approvals → item** for eligible withdrawal. Keep build locks and inherited-approval limits. Undo and Retry stay where the matching receipt or error appeared, including Undo during the owner-request grace period. |
| Questions: answer, defer, inspect evidence; open and compare pictures, pick, Neither, Later; recover delivery | **Open → Questions → item**. **Done → Questions → item** replaces Answered and retains history and eligible Undo or Reopen. |
| Your steps: open or copy instructions; report Done or Cannot do; review outcomes and retry | **Open → Your steps → item** or **Done → Your steps → item** for completed outcomes. |
| Pull requests: open PR, inspect checks and required pictures, Approve the current head or Send back, refresh or retry | **Open → Pull requests → item**, with existing review and approval safeguards. |

## Review and verification

- **Standards.** Ready for a throwaway branch. Fixed unlabeled filter controls, truncated board titles, arbitrary primary emphasis on a pictured choice, and primary treatment for Remove Go. The debug-only entry contains no product mutation and is compiled out of release builds. I did not apply production architecture or completeness expectations to the throwaway record fixtures.
- **Spec.** Ready for design review. Four distinct layouts, the same fixture and count, a before reference, and 13 pictures. The full legacy action map describes the real build; the fixture does not prove every action or reproduce the shipping chrome. An extra isolated input probe reached the Saved reader and its Move to inbox and Dismiss buttons, and reached the Dismissed reader. Its OCR did not confirm the Restore button, so I did not count Restore as input-verified.
- **Risk.** The native capture ran on private Sway and a temporary runtime and config, without real project paths or writes. The running mock starts before Shell loads records. No persistence, wire formats, or approval code changed. No test agents started or windows left open. The coordinator can retire the exited command terminals `t3cf`, `t3cn`, `t3cp`, `t3cr`, `t3cv`, `t3cw`, `t3cz`, `t3d9`, and `t3dc`.
- **Verified.** `docket check` in the ticket checkout returned `valid: true`, with existing ticket warnings. Prototype commit `05c221b765e784b0e0f75acdacdabd75c019493e` passed before sync. After merging integration tip `fe67aacf`, closeout printed `check_gate docket-d9w: ok` and `gates design/docket-d9w-dashboard: ok` at HEAD `a0ee5ad2a1aa8560d4c8f45b7d74efe64ef25f69`. The old-base whitespace check found two blank lines in the incoming `docket-6wr` and `docket-nwi.14` briefs, reproduced on the integration tip alone; the check below isolates this build’s paths. All 13 pinned PNGs match both sets of local captures byte for byte. The worktree is clean. No product gate or browser suite applies to this design round.

### Recorded mockup gates, in order

1. `git diff --check fe67aacfd97a59be2a02c00d1f3da70fb4861f0d...HEAD`
2. `/usr/sbin/mise exec -- cargo fmt --all --check`
3. `nice -n 19 env CARGO_BUILD_JOBS=4 CARGO_PROFILE_DEV_DEBUG=0 CARGO_BUILD_WARNINGS=deny /usr/sbin/mise exec -- cargo build --locked -p docket-cli`
4. `python3 scripts/dashboard-prototype-capture.py --output .pi/merged-d9w-check`

Remaining work: owner picks a design. The real build needs the approved IA note committed with the navigation change, and needs verification of every live action, count, and project scope in the actual Shell. The prototype branch and its stand-in chrome are not for merging.

## Pictured options

Before:

Image: https://github.com/rpmessner/docket/blob/5280db67859ca490512030cf96cf4c862addece3/docket-d9w/wide-dark/before.png?raw=true

Open, wide dark, A–D:

Image: https://github.com/rpmessner/docket/blob/5280db67859ca490512030cf96cf4c862addece3/docket-d9w/wide-dark/needs-you.png?raw=true
Image: https://github.com/rpmessner/docket/blob/5280db67859ca490512030cf96cf4c862addece3/docket-d9w/wide-dark/review-queue.png?raw=true
Image: https://github.com/rpmessner/docket/blob/5280db67859ca490512030cf96cf4c862addece3/docket-d9w/wide-dark/action-board.png?raw=true
Image: https://github.com/rpmessner/docket/blob/5280db67859ca490512030cf96cf4c862addece3/docket-d9w/wide-dark/owner-desk.png?raw=true

Open, compact light, A–D:

Image: https://github.com/rpmessner/docket/blob/5280db67859ca490512030cf96cf4c862addece3/docket-d9w/compact-light/needs-you.png?raw=true
Image: https://github.com/rpmessner/docket/blob/5280db67859ca490512030cf96cf4c862addece3/docket-d9w/compact-light/review-queue.png?raw=true
Image: https://github.com/rpmessner/docket/blob/5280db67859ca490512030cf96cf4c862addece3/docket-d9w/compact-light/action-board.png?raw=true
Image: https://github.com/rpmessner/docket/blob/5280db67859ca490512030cf96cf4c862addece3/docket-d9w/compact-light/owner-desk.png?raw=true

Done, wide dark, A–D:

Image: https://github.com/rpmessner/docket/blob/5280db67859ca490512030cf96cf4c862addece3/docket-d9w/done-dark/needs-you.png?raw=true
Image: https://github.com/rpmessner/docket/blob/5280db67859ca490512030cf96cf4c862addece3/docket-d9w/done-dark/review-queue.png?raw=true
Image: https://github.com/rpmessner/docket/blob/5280db67859ca490512030cf96cf4c862addece3/docket-d9w/done-dark/action-board.png?raw=true
Image: https://github.com/rpmessner/docket/blob/5280db67859ca490512030cf96cf4c862addece3/docket-d9w/done-dark/owner-desk.png?raw=true
