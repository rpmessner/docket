# docket-4bo.9: remote window draft

Ready for owner review, not approved for implementation. `docs/specs/docket.md` links to `docs/specs/remote.md`. A separate draft keeps proposed commands and state tables out of the approved decision sequence. R1–R14a distinguish owner choices from recommendations. The state-machine-skeleton principle separates link recovery from action confirmation: Retry reads, Send again needs a checked absence and an owner click.

Branch `docs/docket-4bo.9-remote-spec`, commits `29a4f00` and `e3004d2`. No push. Claimed the ticket in the main checkout. Left the four pre-existing worktree ticket changes alone.

## Questions to file

1. R3: How does `--machine` fit the single window? Recommend initial selection only, Local by default. Keep history, drafts and pins separate by Herdr ID and session. Don't let aliases or unqualified automation retarget writes.
2. R5: Is the machine visible enough? Recommend a permanent switch, machine and project on decisions, GitHub on pulls and the destination on Approve. Explain empty Go decisions separately from approved work. Review at both widths.
3. R7: Should inactive machines keep refreshing? Recommend polling visited machines every ten seconds after completion, a 15-second read deadline, memory-only snapshots and per-source errors. Compare 21 reads to the prototype before changing cadence or adding a signal.
4. R9–R12: Accept the proposed versioned snapshot, detail and owner commands, private local drafts and persistent far ID receipts? Recommend keeping IDs across restarts, reusing the same ID on explicit retry and retiring an absent ID before replacing a changed request. If publication can't be proved either way, keep it unconfirmed. This trades storage and occasional manual investigation for no duplicate effects.
5. R11: Accept a headless owner path under the existing owner assertion model, including Approve? Recommend only the listed window operations, fresh URL, head and version checks, separate watch approvals and no new automation permission. No change to merge verification. This is not authenticated authorship.
6. R13a: May the launcher split far launch from local Focus? Recommend a headless launch returning a verified address, one global coordinator per machine and no fallback launch on Focus failure.
7. R13b: Who owns automatic notices? Recommend the open window tracks intervals per machine and asks the far docket to recheck and deliver. Keep startup baselines across reconnects, no automatic uncertain resend, desktop alerts here.
8. R14a: Allow Review of later repo requests remotely? Recommend yes only after local setup and explicit amendment of docket-ir2. Until then disable remote Add. Never bootstrap from this window.

## Proposed slices, in order

Each row ends with an owner trial. Use disposable data for writes. All require approval of the relevant proposals first. Numbers in the last column refer to earlier rows.

| # | What to try | Blockers |
| --- | --- | --- |
| 1 | Switch Local / work_mac. See the far picker, Questions, Go and GitHub pulls read-only in the real window. Compare a shared pull and an empty Go list. Disconnect and Retry, then try a missing CLI. | R3, R5, R7, R10. Compatible headless install and locally configured checkout, not a remote setup script. |
| 2 | Read a question and evidence, type offline, restart, answer, lose the reply and check far history. Change the question before sending. Reopen from Answered and resend only a failed notice. | 1, owner command and receipt decisions. Include crash and duplicate probes here. |
| 3 | Complete a step with a result, decline another, check history and see a matching owner hold retire. | 2 |
| 4 | Read pull details and images. Approve on one machine only, compare ticket and watch-only receipts. Send back a failing head and change it. | 2, explicit approval path decision and controlled GitHub fixtures |
| 5 | Switch projects and All projects at both widths. Pin, search, open Board, List, Graph, Timeline, Backlog, drawer and documents. Return to independent history on each machine. | 1, 2, 4 for combined decision views |
| 6 | Choose a far coordinator, start, focus, resume and start fresh. Observe global coverage and try a vanished address. | 1, 2, far launcher and local Herdr focus support |
| 7 | Grant and remove Go, inspect pickup and a ready wake, set both limits, try batch Undo and stale triage. Check alerts and pull outcomes through reconnect. | 3–6, notice ownership decision |
| 8 | Review a later request on the configured machine, decline one and add another. Confirm Local stays unchanged. | 1, 2, docket-ir2 amendment. Skip until authorized. |

Not included: implementation, setup, reverse direction, macOS window, cross-clone sync, whole-project parking and a change signal. The brief ends at a spec. Setup belongs on each machine; parking and the reverse window are deferred. The trial did not justify a signal. No new tickets filed. Coordinator owns questions, filing and close-out.

## Standards

Reviewed against `84a68886a6689feb1aeccfa727985e47fe477d0b`. No open findings. Both tables specify guards, effects and default refusals. The approved spec gained only a link. No code, private host details or config changes. Declined to judge implementation style since there is no implementation.

## Spec

Important, fixed in `e3004d2`: R9 lacked a transition for a pending reply; R10 now distinguishes hold expiry on a full refresh from preview reads. R11 uses a choice array matching the existing question model. No open critical or important findings. Owner preferences remain open above. No visual claims from the prototype beyond docket-4bo.6.

## Risk

Important, fixed in `e3004d2`: absence can race a delayed original. R9 and R12 specify the retirement command and serialization before replacement. Nested lookups inherit the store and protocol. No open critical or important document findings. A shell assertion on the three-dot Git diff printed `only the two spec files changed`. That proves scope, not distributed correctness. Crash recovery, launch behavior, read cost and delivery races need the future trials. No runtime, window, far-machine or browser checks. No terminals started.

## Verification

`git diff --check 84a68886a6689feb1aeccfa727985e47fe477d0b...HEAD` passed. Local document probe: link resolves, four JSON examples parse, Markdown table widths and path check OK. Main `docket check` returned `valid:true`, `errors:[]`. Worktree commit hooks warned about existing missing Go on docket-eol and docket-r1l. Extra main `docket check --all` found eight unrelated layout errors under builds for docket-dnc.24, docket-dnc.37.17, docket-dnc.44, docket-ds5 and docket-ghb. No changes to those files.

Final docs-scope gate `python3 scripts/guard_text.py`, exit 0:

```text
text guard ok (482 tests, 0 expectations)
```

The guard counts Rust tests, not Markdown correctness. No Rust suite or full gate requested for this docs-only change.
