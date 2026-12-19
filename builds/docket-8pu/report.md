# Report: docket-8pu

Journal every delivered notice (approvals and question answers), and find why a question answer's notice was lost on another machine.

## Summary

- **New journal kind `notice_sent`** (`Detail::NoticeSent { subject }`). Written once per delivered approval (`pull <url>`) and per delivered question answer (`question <id>`). Never contains notice text.
- **Older readers skip unknown kinds.** `docket-wire` gets a `Detail::Unknown` catch-all (`#[serde(other)]`), and the CLI summary skips it. Before this, the summary failed the whole read on any unknown kind.
- **Answer loss: not reproduced; candidates ranked below.** The logged failure path is ruled out as the cause (answers already journal `NoticeFailed`). One silent path exists (parked repos). With this build, the journal can distinguish the candidates on the other machine.
- **Not done (scope):** no routing or wording change; no rollout split (see Merge Danger).

## Evidence

Commits on `fix/docket-8pu-notice-journal`, base `f538a2dc`:

- `0101759b` fix(docket-8pu): older readers skip unknown journal kinds; add NoticeSent kind
- `6d9bd6c5` fix(docket-8pu): journal every delivered approval and question answer
- `cb9ba1ce` fix(docket-8pu): merge unknown-kind skip into the no-row arm (clippy fix from the first gate run)

Tests (red-green not separately observed; the tests were written alongside the code):

- `ui::summary::tests::unknown_kinds_are_skipped_and_known_ones_still_render`: a line with an unknown kind between `approved` and `notice_sent` lines is skipped; the two known lines render. Passes.
- `input_tests::delivered_answer_is_journaled_without_its_text`: a delivered answer writes `NoticeSent { subject: "question <id>" }`, no `NoticeFailed`, and the answer text is not in the journal. Passes.
- `input_tests::wake::watched_approval` (fake `hc`, isolated child): after approval, the journal has `NoticeSent { subject: "pull https://github.com/demo/gamma/pull/7" }`. Passes.
- `cargo fmt --all --check`: clean.

Final gate (closeout, under the shared lock, from `~/dev/utils/docket`), at HEAD `cb9ba1ce`:

```
flock /tmp/claude-1000/s/154433767668/scratchpad/gate.lock timeout 3600 python3 ~/.agents/skills/dispatch/scripts/closeout.py gate docket-8pu --gate 'nice -n 19 env CARGO_BUILD_JOBS=3 RUST_TEST_THREADS=3 scripts/gate.sh'
```

Result: `check_gate docket-8pu: ok`, `gates fix/docket-8pu-notice-journal: ok`, exit 0. The gate covers fmt, clippy (warnings denied), the workspace tests, `cargo deny`, the lint floor, the guard text and the Python unit tests.

The first gate run failed at clippy (`match_same_arms`, pedantic) on my `Unknown` arm. Fixed in `cb9ba1ce`; the gate was rerun at the new HEAD.

## Answer loss: trace and candidates

Trace, answer to send (`docket-window`):

1. `questions.rs::respond` → `store.respond` (`docket-core/src/question/store.rs`) saves the answer and returns `notification` only if the transition has `Effect::Notify`.
2. `questions.rs` (around line 388): the notice is queued only `if let Some(message) = change.notification && !self.parked(&root)`. Otherwise nothing is queued and nothing is journaled.
3. `inbox.pending` is set. Every `Action::Answer` path reaches `deliver()`: the click path (`click_question`), the control socket (`server.rs`, only for `Request::Send`, which the CLI `docket ui answer` uses), and keyboard-driven paths go through `question_action`. I checked all callers; the control socket for `Request::Action` does not call `deliver`, but the CLI always sends `Request::Send`.
4. `deliver_using` takes `pending`, builds the route from `config.notices(root, herdr snapshot).ticket(job.ticket)`, and calls `delivery::answer` → `answer_result`:
   - `NotConfigured`/`Parked` route → `Refused` → `NoticeFailed` journaled (this now also journals success).
   - asker address still a live terminal with the same name and agent → `send_result` → `guarded` paste.
   - otherwise `route.address()` → `tell` → `get(address)` → `guarded` paste.

Candidates, with what distinguishes them in the other machine's journal (now that success is recorded):

| Candidate | Evidence in code | Journal signature on the other machine |
|---|---|---|
| **A. Repo parked at answer time.** The notice is dropped before `deliver` (step 2). No journal line, no pending entry. | `questions.rs` `!self.parked(&root)`; `Model::refresh_parking` | No `notice_sent` and no `notice_failed` for that question. Repo listed as parked in routing config. |
| **B. Paste reported Ok to an address that is not the live coordinator.** The route is resolved at send time from holders/scopes; `tell` checks only the terminal exists, not that it is the coordinator the route was for. | `answer_result`, `tell`, `ticket()` in `coordinator/notices.rs` | `notice_sent` present for the question, coordinator got nothing. Same family as docket-8cn's routing suspect. |
| **C. Answer never reached `deliver`.** Ruled out for CLI and click paths. | Callers listed above | No `notice_sent` and no `notice_failed`. Not A (repo not parked). |
| **D. Logged failure.** Ruled out: failures already journal `NoticeFailed`. | `deliver_using` | `notice_failed` present. Not this loss. |

Not reproduced here: I have no other-machine journal and no live Herdr coordinator. A is the only candidate that loses a notice with no trace at all, and it is by design (parked repos are not watched). Changing it changes routing, which the brief leaves alone. **Recommendation:** on the other machine, check its journal for the lost answer's question id. Neither `notice_sent` nor `notice_failed` plus a parked repo means A. `notice_sent` with no coordinator reply means B. Owner decision needed before any change to A.

## Review notes

**Standards.** fmt and clippy clean at HEAD. `summary.rs` splits pure row rendering (`rows`) from `print` so the skip behaviour is unit-tested. Wire change follows the existing `Detail` pattern; `Unknown` is documented as never written.

**Spec.**
- Delivered approval leaves a journal entry: done (`pulls.rs`, `tell_pull` on `Receipt::Sent` for `Notice::Approval`). Deferred and resent approvals go through `tell_pull`, so they are journaled too. A deduplicated approval that returns early writes nothing (no new delivery).
- Delivered answer leaves a journal entry: done (`questions.rs`, `deliver_using`).
- Older reader skips an unknown kind: done (`Detail::Unknown` + summary test).
- Notice wording and routing unchanged.
- Answer-loss cause: candidates only (see above).

**Risk.**
- **Wire format (Important, open, owner decision):** older CLI readers fail on `notice_sent` (see Merge Danger). Not fixed here; you asked to be consulted before splitting.
- **Persistence:** no new files. The journal is append-only; no schema change to `notices.json` or store files.
- **Concurrency:** the new record uses the existing journal lock. No new concurrency.
- **Public API:** `Detail` gains a variant and `Unknown`. Any external consumer matching `Detail` exhaustively breaks; within this repo nothing else matches it.
- **Duplicate records:** a success send racing a replay (docket-8cn's known duplicate case) can write two `notice_sent` lines for one approval. Harmless for the summary; noted.

**Open findings.** None Critical or Important within this PR's scope. The two open items are the rollout question and the answer-loss cause.

## Remaining work

- Owner decision: split the writer behind a later release (see Merge Danger).
- Owner check on the other machine's journal for the lost answer (see candidates table).
- Follow-ups for the coordinator to file (I did not create tickets):
  1. Show capped uncertain approvals as undelivered in the window (carried from docket-8cn).
  2. Window-level fake-hc test for approval retry after the coordinator becomes reachable (carried from docket-8cn).
  3. Decide candidate A (parked repo silent drop): journal it, or change routing.

## Merge Danger

Two-step rollout. This PR makes readers skip unknown kinds and writes the new kind in the same change.

- **Older installs fail on the new kind until updated.** Any machine running a CLI built before this PR fails `docket ui --summary` on the first `notice_sent` line in its journal (`serde_json` unknown variant). The journal is per machine, so each machine breaks only after this window writes a delivery on it. The failure is the reader, not the window: the window keeps working.
- **Proposed split (needs your approval, not done):** release the reader change first (this commit `0101759b` plus the summary tests), let every machine update, then merge the writer commits (`6d9bd6c5`, `cb9ba1ce` minus the summary part). Cost: a second PR and a delay before approvals are journaled.
- **Alternative:** keep one PR and update every machine's CLI in the same window before the window restarts.

Asking you before splitting, as the brief requires.

## Try it

Not user-facing. Design: none, no visible change. Journal entries only. No preview, no `devserve`, no walkthrough, no recording.

## Ticket

docket-8pu status untouched (claimed by coordinator). No new tickets created. No terminals started. No test sessions created, so no `hc kill` addresses to list.
