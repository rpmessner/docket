# docket-dnc.10 — Questions and answering

Ready for Ryan’s live check. Stacked `feat/docket-dnc.10-questions` on `033861d` (drawer PR #32 including its records). Clean worktree, hooks passed. No push, merge, public ticket edits or protected-config changes.

- `f0bdea6` — shared guarded Herdr delivery; compare the displayed question with the locked record before writing.
- `f1d24d6` — question control messages, CLI, help, `--skill` and walking help tests. Build together with the following window commit, which handles the new enum variants.
- `b441b32d9c441a188cddef77ad9318c97cb3bb67` — cards, editor, badges, evidence drawer, navigation and tests.

## What changed

Board and Graph `?` badges, and the ticket drawer link, select the waiting question. The screen puts waiting questions first, followed by evidence requests, answers and withdrawals. Confirm accepts, choice submits one option, multi toggles options before Send choices. Every open card takes written text, Ask for more evidence and Not now. Not now keeps the waiter alive. Change answer reopens rather than overwrites. A ticket or Markdown file opens in the shared drawer. A URL shows its address with an explicit browser action; it is not fetched automatically.

The core lifecycle already had every operation. No question states or file keys added. `Questions::respond` and CLI `change` share locked publication and the existing machine. Only after successful publication does the window schedule the same guarded delivery as the CLI, off the UI thread. A failed notification can be retried without another write. The retry checks the current record. Delivery feedback is per window/repo session, not stored on a question.

The GPUI 0.3 probe used `EntityInputHandler`, native UTF-16 replacement and wrapped `StyledText` layout. It passed single-line Unicode replacement and multiline geometry under the workspace lints. Enter inserts a newline; the button submits. The editor supports caret positioning, editing and clipboard shortcuts. No workaround or additional dependency.

`docket help ui send` describes `question ID`, `evidence ID NUMBER`, and Ryan-only `answer ID` responses. Both it and `--skill` warn that the open window may be the user's and answering records a real answer. All answers below were synthetic in `target/qa/repo`, with PID-targeted isolated windows. No user question was answered.

## Live transcript

Plain `hc run` asker t3z created `test-q-cc4e40080378653b`, then ran `question wait`. The window answered `Board first`. Wait exited 0, answer `{"write":"Board first"}`, one history entry. `hc get` reported no agent status, so the existing send guard correctly declined to paste into a plain process. Separately t40 created `test-q-5875a53d0bcc0d29` and exited. After `Graph first`, a fresh wait returned answered with one history entry. The window showed not delivered.

For the positive delivery check a throwaway non-agent receiver reported `working`, ran the real wait, and read the terminal input. Final binary, PID 3349029, receiver `qa-live-final` t4b:

```text
question new --ticket test-1 --kind text --title live --ask 'Which view should open first?' --recommend Board --evidence test-1
asked test-q-fcd20c9e360117ca as t4b
question wait test-q-fcd20c9e360117ca --timeout 900 --json
ui send question test-q-fcd20c9e360117ca
ui send answer test-q-fcd20c9e360117ca text 'Open Board'
wait exit 0
{"answer":{"write":"Open Board"},"history":[{"at":"2026-12-13T07:23:41.544490473Z","action":{"write":"Open Board"}}],"status":"answered"}
received [docket question test-q-fcd20c9e360117ca] answered {"write":"Open Board"}
ui send answer test-q-fcd20c9e360117ca reopen
received [docket question test-q-fcd20c9e360117ca] reopened
receiver exited 0
ui send answer test-q-fcd20c9e360117ca text 'Keep Board'
question wait test-q-fcd20c9e360117ca --timeout 0
wait exit 0
{"status":"answered","answer":{"write":"Keep Board"},"history":[{"at":"2026-12-13T07:23:41.544490473Z","action":{"write":"Open Board"}},{"at":"2026-12-13T07:23:49.472092954Z","action":"reopen"},{"at":"2026-12-13T07:23:59.87516022Z","action":{"write":"Keep Board"}}]}
```

Reopen cleared the current answer, retained the earlier one and notified the receiver. With t4b gone, the card showed the failure. Resend left the same three entries, verified via `question show`. `ui events` contained zero matches for the tested answer strings. Tested accept, pick, multi mark/pick, not-now and needs-evidence separately. The hidden card refused a reply while narrow evidence was open; Back restored it.

## Copy and evidence

- “Nothing is waiting on you. Answered questions are kept below.”
- “Answered · sending to <asker>…” then “Answered · sent to <asker>”.
- “Answered · not delivered to <asker>. Saved on disk. Choose Resend to try again.”
- “Reopened · sent to <asker>”, with the same failure and retry treatment. “Waiting for evidence” groups pending agent work.
- “Write an answer before sending.” “Evidence no longer available. Go back to the question.”

Public fixture-only `ui shot` files in `builds/docket-dnc.10/evidence/`: `board-badge.png`, `graph-badge.png`, `confirm-narrow.png`, `choice-narrow.png`, `evidence-ready.png` (multi), `evidence-ready-narrow.png`, `sent-final.png`, `reopened-final.png`, `failed-final.png`, `failed-final-narrow.png`. Remaining wide/narrow captures in the worktree’s `target/qa/shots/` include `live-open`, `confirm`, `choice`, `multi`, `later`, `sent`, `reopened`, `history`, `needs-wide`, `needs-narrow` and `marked-narrow`.

## UX critique and review

**Affordance, important, fixed:** the first wide evidence shot hid all response controls, forcing Ryan to close the evidence first. The final wide shot keeps the card actionable alongside the file. Narrow evidence still replaces the list with Back to question. **State visibility, pass:** focused border, checked options, explicit success/failure text and Resend were identifiable in captures. **Typography, minor:** very long lists and wide cards can require significant scanning. Physical keyboard/IME comfort and final visual acceptance are for Ryan. No brand guide assessed.

**Standards:** reviewed `033861d...HEAD` directly. Machine guards, read-only evidence and shared core publication; no CLI import in the window, no lint exceptions. **Spec:** real GPUI dispatch selected both badges and accepted a confirm. Native input and multiline geometry, waiting, failure, re-open and delivery tested. Ryan still needs to answer a real agent’s card himself. **Risk:** the socket now has real write authority. The existing private socket and explicit answer verb remain the boundary, not proof of who typed the command. The stale-card regression refuses an old card after an answer/reopen cycle. A stub transport read the already-published file; the journal test found no submitted text. No new question persistence format. Unsaved input is not copied into offscreen screenshots. Delivery receipts and retry controls do not survive restarting or switching repos.

## Gate and teardown

`scripts/gate.sh` exit 0; formatting and Clippy clean, 110 Rust tests including doc tests (33 window), zero failures. `git diff --check` clean and `docket check` valid. Full log `target/qa/gate.log`:

```text
advisories ok, bans ok, licenses ok, sources ok
lint floor ok (68 entries, 5 crates)
text guard ok (108 tests, 0 expectations)
.........
----------------------------------------------------------------------
Ran 9 tests in 0.394s

OK
```

Windows and private headless display closed by PID. The scratch-only launcher restored normal XDG paths before execing hc. `pgrep` before and after: same two herdr-core serve PIDs 62445 and 1415835 (the previously reported isolated core); no extra server. Terminal removal left to coordinator. First receiver protocol probe t41 was not recognized as working; its waiter exited 0, and its wrapper has a bounded read timeout. The successful receiver runs t44 and t4b exited 0.
