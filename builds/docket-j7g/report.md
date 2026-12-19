# Report: docket-j7g

Window test: an approval made while the coordinator is unreachable is delivered once it is reachable, and the journal records it. The test found two bugs. Both are fixed.

## Correction to my earlier question and to docket-8pu

- My first question said the replayed approval was sent once and only the journal line was missing. That was wrong. The first red run failed at the message assertion: nothing was sent after the coordinator came back.
- docket-8pu's report says deferred approvals go through `tell_pull`. That is wrong for the deferred replay path. `Record::replay` in `wake/deferred.rs` sends the approval and never journals it. `NoticeSent` is written only by the live `tell_pull` send and by the question path in `questions.rs`.

## Summary

- **Bug 1 (nothing sent):** `resume` in `wake/deferred.rs` ran on the in-memory book. A refused approval is written straight to disk by `record_approval`, so the loaded book never saw it and the approval was never a candidate. `resume_sent_back` already reloaded first; the install path did not. Fix: `resume` reloads the on-disk rows before computing candidates.
- **Bug 2 (no journal):** the replayed send returned `Wake::Approved` but nothing journaled it. Fix, as you specified: in the resume update callback, `Ok(Some(Wake::Approved(pull)))` journals `NoticeSent { subject: "pull <url>" }`. Only a real paste returns `Approved`, and the journal is present-guarded, the same guard as `tell_pull`. No routing or wording change.
- **Replayed answers:** no gap. Answers have no deferred-book subject. A failed answer is resent by the user through `Response::Resend`, which calls `deliver`, and `deliver` journals `NoticeSent` on success and `NoticeFailed` on failure. I added a regression case (`resent_answer_is_journaled_once_when_it_is_delivered`) that passes.

## Evidence

Commits on `test/docket-j7g-approval-retry` (base `1798934f`):

- `8933bd23` test(docket-j7g): approval made while coordinator unreachable is delivered once reachable. Red regression test and the fake-hc `unreachable` flag (`get t99` exits 1). Red at the message assertion.
- `eba35140` fix(docket-j7g): journal approvals delivered by the deferred replay. The reload plus the `NoticeSent` arm. Test cleaned up to use `reinstall` (routes re-read) instead of Refresh.
- `b8da2458` test(docket-j7g): resent question answer journals NoticeSent once.
- `3e0be073` test(docket-j7g): rename binding flagged by clippy `similar_names`.

Checks run:

- Red before the fix: `approval_made_while_unreachable...` fails at the message assertion (`left 0, right 1`).
- Mutation check: with the `NoticeSent` arm removed (reload kept), the test fails at the journal assertion (`approval_retry.rs:69`). The arm is restored.
- Focused: `cargo test -p docket-window -- wake approval send_back pulls questions`: 269 passed, 0 failed.
- The waits are virtual-clock (`s.wait`), not sleeps.

Final gate, run from `~/dev/utils/docket` under the shared lock, at HEAD `3e0be073`:

```
flock /tmp/claude-1000/s/154433767668/scratchpad/gate.lock timeout 3600 python3 ~/.agents/skills/dispatch/scripts/closeout.py gate docket-j7g --gate 'nice -n 19 env CARGO_BUILD_JOBS=3 RUST_TEST_THREADS=3 scripts/gate.sh'
```

Result: `check_gate docket-j7g: ok`, `gates test/docket-j7g-approval-retry: ok`, exit 0. The gate covers fmt, clippy (warnings denied), the workspace tests, `cargo deny`, the lint floor, the guard text and the Python unit tests.

An earlier gate run at `b8da2458` failed on clippy `similar_names` in my new test (renamed in `3e0be073`). Its log is `builds/docket-j7g/gate-fail-1.log`.

## Review notes

**Standards.** fmt and clippy clean at HEAD. The new `NoticeSent` arm follows the existing `tell_pull` shape. The test uses the existing fake `hc` and harness patterns.

**Spec.**
- Approval made while unreachable is delivered once reachable: done, and asserted (one message, one journal line, no resend on the next refresh).
- Journal has `notice_sent` for it: done.
- Replayed answer journals: checked, no gap; regression case added.
- No routing or wording change: confirmed.

**Risk.**
- Persistence: no new files, no schema change. The reload only re-reads the existing `notices.json`, the same as `resume_sent_back` already does.
- Concurrency: the replay token and the `Running`/`Cooling` state machine still gate starts. A `Refresh` during a running replay does not start a second worker. The reload runs on the UI thread, with no new threads.
- Duplicate journal risk: `record_approval` drops the waiting row on a confirmed paste, so a later replay has nothing to send. Only one `NoticeSent` is written per approval (asserted over two more refreshes).
- Wire format and public API: no change; `NoticeSent` already exists.

**Open findings.** None Critical or Important. Unverified: no Herdr-live run (fake `hc` only). The approval that is refused at click time journals no `NoticeFailed`; that is existing behaviour, not in scope here.

## Remaining work

- docket-8pu's report needs its deferred-approval claim corrected by the coordinator (this report says so).
- Coordinator to decide whether the reload-before-resume is also wanted in other callers (none found in this review).

## Try it

Not user-facing. No preview, no `devserve`, no walkthrough, no recording. No `hc` test sessions were started, so there are no `hc kill` addresses to list.
