# docket-pbu — quiet coordinator notices

Branch `fix/docket-pbu-quiet-notices`, base `8a98a5fe6e1fcd6ec9d9ab802d582851862de54d`. Clean checkout. No push or PR. Headless GPUI tests only; no scratch desktop window opened or left behind.

## Reproductions before the fix

Used the window input harness, temporary Git repos and recording hc, with gh listings and outcomes stubbed. No live PR was merged. The initial snapshot pasted `ready: test-1.1` before the next listing showed its live build label. Rewriting the tracked ticket closed/open/closed/open/closed with the shared Go mark intact pasted the same ready line twice. Closing a blocker also pasted immediately. A disappearing unapproved #7 sent `alpha #7 merged`; an approved #7 sent the approval pointer and two merged lines when the listing replayed. The window acted on first sight and every pull disappearance, respectively.

## Guard and delivery

The state-machine-skeleton principle put the pending guard in `crates/docket-window/src/wake/pending.rs`, separate from the delivery receipt. The input is the ready Go queue filtered by unclaimed pickup. Existing stale-claim Go approvals remain eligible, but a new claim consumes a wake.

| State | Input | Next / effect |
| --- | --- | --- |
| Seen | partial observation | Seen, no send |
| Seen | next full read still eligible | Settled, offer to receipt |
| Settled | observation or refresh | Settled, offer to receipt |
| Settled | dispatch | Sent |
| Sent | proven refusal with retry | Settled; receipt controls timer |
| Sent or Dropped | observation or refresh | unchanged, no offer |
| any | withdraw | Dropped |

Leaving the queue removes the entry. A hold or owner wait removes it until release. A live build retires an existing receipt. If files stay quiet, the watcher checks for pending notices every 15 seconds and requests a full snapshot; partial callbacks don't count as that read. New coordinator catch-up remains immediate, startup stays baselined.

Docket cannot identify who merged. `[docket] alpha #7 is merged.` goes only to the still-current coordinator that received the window approval. The approval callback and forced pull refresh can finish in either order. The second completion sends; a repeated listing disappearance does not. Receipts are window-local, not durable. Closed-without-merge unchanged.

## Verification and review against base

- Standards: table-driven guard with TABLE test; no lint or protected changes. Hooks passed. README and decisions 22c/33a updated.
- Spec: all 35 recording-hc wake tests passed, including transient sync, build before second read, lone Go with no further file events, dependency closure, holds, question and pull release, immediate approved merge and repeated disappearance, unapproved merge, closed PR, catch-up and retries. Window suite 201 passed.
- Risk: a lone Go must not depend on another edit. The headless timer test observed silence before the timeout, then one delivery without another file event, still one after reread. Like any snapshot, a build starting after confirmation cannot retract an in-flight paste. No real coordinator or GitHub operation used for reproduction.
- `docket check` valid; existing stale closed-ticket mark warning for docket-b1n untouched. `scripts/gate.sh` exit 0. Tail:

```text
advisories ok, bans ok, licenses ok, sources ok
lint floor ok (68 entries, 6 crates)
test tests::platform_names_stay_in_platform ... ok
text guard ok (337 tests, 0 expectations)
Ran 10 tests in 0.270s
OK
```

Commits: `f729b85` ticket, `97597ff` guard, merge behavior and tests, `b16a264` docs.
