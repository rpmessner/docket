# Spec: Docket phone inbox

Ticket: docket-ynu · [Design pack](phone-inbox.design.md) · Draft for owner approval. No implementation is authorized by this draft.

## Goal

Open Docket's needs-you list in Herdr on the phone. In a verified owner-only setup, answer a supported question, finish a step, or Approve a pull request at the exact head shown, without opening the desktop window.

## Why

The owner asked for better phone integration with Herdr. Waiting for Approve accounted for about 16.5% of build wall time in the survey cited by the ticket. Success is being able to make the same decision away from the desk, not giving the phone a faster or less guarded route to merge.

## Non-goals

- A native phone interface, Herdr changes, push notifications, notification actions, or a new network service. The phone check gave no usable result: whether Herdr notifies for a blocked terminal, while the app is open or in the background, is unverified. The inbox relies on the queue being visible when opened, not on a notice.
- Changes to the desktop window, merge verdict, merge command, receipt formats, or existing remote approval protocol. The inbox does not merge, send back, grant Go, reopen, dismiss, or run the commands in a step.
- Discovering arbitrary repos or acting on remote or watched checkouts from v1. Run the inbox on the recording host; show that host's locally tracked, readable Docket projects under the existing project scope. Herdr aggregates terminals, not Docket stores.

## Decisions

1. (user) **One terminal and one record.** Docket runs as a long-lived foreground program inside a Herdr core terminal. It reads the same questions, Your steps, and PR candidates that the local owner sees. It talks over Herdr's existing SSH connection; the desktop Docket window needn't be running. The new surface invokes the same guarded Docket operations as the window. It never creates approval questions, shells out with an owner override, acts as a signing client, or writes its own records or receipts. Share the approval operation, not just its final disk write; retain window policy and delivery behavior even if shared code must move.
2. (user) **Who can write.** Phone writes require an OS account and a Herdr environment only the owner can use. They stay off in today's shared setup until that separation is proved. The owner's SSH login connects the phone to the owner account on the recording host; existing Docket owner operations run there as that same owner. SSH alone does not prove who typed into a PTY. Only the owner can attach or inject input. Agents cannot invoke or modify the owner write environment, access its credentials, or write the protected records outside the inbox. Run trusted installed code, not an agent-writable build. Prove the boundary from operating-system and Herdr access controls, not a terminal label, process name, SSH environment, `--owner`, or agent hooks. A separate owner core under an unrestricted shared account is not sufficient. Until that boundary is proved, refuse all three mutations before reaching an owner writer; show “Owner access required” instead of a mutation editor. A read-only view must not widen existing read access or expose private records on a shared terminal; do not start it where that cannot be shown. Verify the deployment and record-store boundary in scratch before enabling writes. This spec makes no changes to the owner's machine.
3. (agent call) **What needs you.** Group by Questions, Your steps, Pull requests; show project and item identity on each row. Questions follow the window's waiting filter (open or set aside, excluding research reviews). Steps are open Your steps, not holds with no step to resolve. PRs are open local candidates for which the current policy needs owner Approve and the window's Approve action is available. A carried approval or another existing approved verdict is not waiting. Do not infer eligibility from `approved: false` alone; an unreadable verdict, wrong target or unresolved evidence is not an invitation to Approve. Do not mark an incomplete read as caught up. Within each group use a stable order and preserve selection by project and item identity, never by screen position after a redraw.
4. (user) **Question and step actions.** Pictured design questions still count as needs-you. Show “Review in Docket on desktop” and offer no pick, including no text alternative. Other supported questions and step outcomes remain answerable on the phone when writes are enabled. Show the current question text, choices and relevant evidence references; support the window's normal confirm, text, single-choice and multi-choice answers, including the existing text alternative where allowed. Keep research reviews out of v1. Show the step instruction, context, expected result and after-step text as provided, including structured instructions. Done may include a result; Cannot do requires a reason. Text stays a draft until explicitly sent. Both writers receive the exact question revision or step snapshot the owner saw; a concurrent desktop change wins through the existing stale-record checks. Publish before notification; “Saved; notice not delivered” is not a prompt to save again.
5. (user; agent call for the live recheck) **Approve exactly what was shown.** Phone Approve must pass the window's checks. Details show project, PR title and URL, relevant review references, and the full head (wrap if necessary). Require a separate deliberate confirmation after opening detail; the terminal's default action is never Approve. Pin the confirmation to checkout, URL, full head and shown review inputs. At commit time re-read authoritative live PR metadata and recheck the head and the same eligibility/evidence as local window Approve, even when there is no marked design. Use the existing guarded publication path and its locks; pass only the originally displayed head. If the PR moved, closed, changed relevant inputs, cannot be verified, or is no longer eligible, write nothing, leave confirmation and redraw. Never silently switch heads or retry a mutation. The local lock cannot stop a GitHub push after the last live read: if that happens, the receipt is still only for the old head; `docket pull show` and the coordinator's exact-head merge pin remain authoritative. Any carry comes only from the existing clean-tip-merge rule, never the phone. “Approved for this head” means receipt saved, not merge authorized.
6. (agent call) **One input surface.** Use ordinary keys that work through Herdr's terminal and key bar. Up/Down and Enter select; Esc returns or cancels before Send; choose an explicit review/send action for each mutation. Herdr compose pastes then sends Enter: a compose submission may update text but must not also confirm a write, select a different item or act as terminal shortcuts. Ignore extra confirmation input during a save. Treat record and forge text as display data: sanitize terminal control characters and never execute links, snippets or pasted text as commands. Refresh on start, periodically while detached, after a write or refusal, and on request. Retain a draft only while its selected revision remains current; never retarget it.
7. (user; agent call for status mapping) **Status describes the queue, not access.** Emit Program Status Protocol OSC 7501 with a stable app identity and `blocked` once a fresh read shows waiting items. Emit `idle` only when all sources are readable and empty. A partial read with confirmed waiting items stays `blocked` with an on-screen warning; if partial and none are confirmed, report `error`, not `idle`. Use `working` for startup/initial read; keep the last settled status during a periodic refresh or save, then publish the new result if it changed. Do not pulse on every poll, emit `done` on each write, or include private data in status. Terminal exit is not a durable “caught up” signal.

### Terminal interaction

| State | Event and guard | Next | Effect |
| --- | --- | --- | --- |
| Loading | Read settles (all, partial, or none) | Queue | Show known rows or empty/error copy; report status from decision 7 |
| Queue | Open a current row | Detail | Bind identity and displayed revision or head |
| Queue, Detail, Review | Refresh settles | Same, or Queue if bound inputs changed | Update health; invalidate a changed or unreadable selection, no write |
| Detail | Prepare a supported action, owner boundary proved | Review | Show exact answer/outcome or full head; wait for separate confirmation |
| Detail | Prepare unsupported action or owner boundary absent | Detail | Explain desktop handoff or owner refusal, no write |
| Review | Cancel | Detail | Do not send |
| Detail | Back | Queue | Leave item without sending |
| Review | Explicit confirmation, owner boundary still proved | Saving | Revalidate authority and live inputs before publication; call the existing owner action at most once |
| Review | Explicit confirmation, owner boundary no longer proved | Queue | Refuse, clear confirmation and refresh |
| Saving | Saved (with or without notice) | Queue | Show durable result and reread |
| Saving | Refused, stale, or result unknown | Queue | Show reason; reread; if outcome unknown show “Check the record before trying again” |
| Saving | Any key or background refresh | Saving | Do not submit again or replace in-flight inputs |

Other input cannot advance a write. The rules: “Opening a row or pasting an answer never sends it.” “Only I can write, and only after I confirm.” “If it changed while I was reading, show it again; never send what I didn't see.” “Once saved, don't ask me to save again because a notice failed.” “If Docket couldn't read part of the list, don't tell me I'm caught up.”

Copy by state: “Checking Docket…”; “Nothing needs you” only after a complete empty read; “Some items couldn't be checked” with per-source status for partial reads; “Couldn't read Docket” with Refresh when all fail. Details show textual actions or a desktop handoff. Review shows “Send answer”, “Mark done”, “Cannot do”, or “Approve this head” with Back. Saving shows “Saving…”; refresh after success leaves “Answer saved”, “Step marked done”, “Cannot do saved”, or “Approved for this head” visible above the list. Movement refusal says “Pull request changed. Nothing approved. Review the new head.”; generic refusals must not claim head movement.

## Acceptance checks

- In the verified owner-only setup, close the desktop Docket window and open a fixture question, step and PR on the host. Open Herdr's phone Inbox without waiting for a notice. The terminal appears under needs-you and lists the same items as the reopened desktop window. Resolve them; the list redraws and moves to idle only after a complete empty read.
- In the current shared setup, where the queue can be shown without widening read access, the three write actions are off. Opening a supported action shows “Owner access required” and never calls an owner writer.
- Answer once from the phone and complete a step with a result; check the desktop shows the same answer and outcome after refresh. Repeat with Cannot do and verify its reason. Simulate an unavailable notice recipient: exactly one record changes and the terminal distinguishes saved from delivered.
- On a disposable PR at A, Approve A from the phone. The unchanged `docket pull show URL --json` reports the matching URL, full A and `owner_approved` where merge policy otherwise permits; the existing merge guard accepts only its normal pinned command at A (test without merging live work). Render A again in a fresh fixture, advance to B before confirmation or the live check, then confirm: no receipt for A or B, clear refusal and B shown on redraw. A push after the live check cannot approve B by that write. Verify the baseline for existing carries, stale approvals and other verdicts stays intact.
- Try the same actions from a representative non-owner terminal on the target deployment. It cannot reach the owner terminal input or operation. An unproved session fails closed even when read access exists. A same-UID unrestricted agent session is not a passing negative test.
- Interrupt one source: known waiting items stay visible and blocked; with none confirmed, report error rather than idle. Desktop-only design entries show no phone pick. Compose text containing action words or newlines; no operation is submitted until the separate confirmation.

## Verification plan

- Exercise the event table as pure transitions and test terminal input/output through a controlled PTY. Cover reconnect, narrow width, long data, compose paste plus Enter, stale selection, and blocked/idle/error without duplicate status on unchanged refresh.
- Drive the shared owner operations from a scratch Docket repo and fixture forge with a controllable head; use existing question/step stale-write, pull receipt, live-evidence and merge-verdict seams. Include concurrent desktop writes, duplicate confirmation, unknown outcomes, live metadata failure, and a head change after the live check. Inspect the actual store and call the existing CLI verdict; do not infer a write from terminal copy.
- Prove the owner input boundary on the chosen deployment with real distinct access contexts and no production records. A desktop `hc get` probe confirms the core recognizes the relevant OSC states. Use an owner phone walkthrough with test data and no live merge to verify Inbox placement and compose behavior before rollout. Foreground and background notices remain unverified and are not rollout criteria. These are proposed test seams for spec approval.

## Ask-first boundaries

- The owner-account/core split or an alternative way to authenticate the human, any device/key/account/config change, and any change to what agents can access.
- Any weaker evidence rule, new approval writer/format, changed verdict, or a path that auto-approves or merges.
- Adding remote or watched mutations, phone design picks, background delivery guarantees, or changes to Herdr or the desktop window.
- Approve this spec first, then approve a pictured design on the implementation ticket before building the visible terminal interface. This draft's text captures are not design approval.

## Left to the builder

Command name, TUI library and key bindings beyond the behavior above; refresh interval, backoff and paging; how to share the existing owner operations without coupling core to a UI, subject to the approved access model. No implementation ticket is authorized before owner spec approval.
