# docket-79v.3 — verified on fix/docket-79v.3-notices

## Terminal inventory (two changes noted)

Templates omit route suffixes and `[docket]` unless otherwise shown. C = routed coordinator (including fallback when applicable).

| Text | Trigger | Receiver | Must act? |
|---|---|---|---|
| needs your decision in Go: IDS (or N new tickets need your decision in Go) | new waiting tickets after startup | C, excluding IDs whose one-use local filing address matches the live route | No for own filings; otherwise review. Missing/unreadable hint: send. |
| ready: IDS | approved work becomes dispatchable and settles | C | Yes, dispatch |
| Backlog: owner tried to approve ID. Complete its proposal. DIAGNOSTICS | incomplete proposal | C | Yes |
| triage: ID ACTION/undo | triage or undo | C | Yes |
| triage: ID removed direct Go. Recheck capacity before dispatch. | direct approval removed | C | Yes |
| [docket question ID] STATUS ANSWER or status pointer to docket question show ID | question response, including accepted merge | original asker if reachable, otherwise C | Yes |
| [docket step ID] done/cannot do. Run: docket step show ID (optional Result) | owner completes or declines step | C | Yes |
| [docket pull] Approved. Verify: docket pull show URL --json | pull approval | pull coordinator | Yes |
| REPO #N sent back: REASON at SHA. Run: docket pull sent-back URL (or design gap count) | owner sends back | pull coordinator | Yes |
| URL at HEAD: advisory check CHECK failed. File a ticket for this failure. | advisory failure | pull coordinator | Yes |
| REPO #N is merged. | confirmed merge and successful approval paste, either order | approval recipient still routed, unless the uniquely linked ticket has the only active hold waiting on this PR URL and hold.by matches that recipient | No for presumed own merge; otherwise reconcile |
| REPO #N closed without merge | confirmed closure without merge | pull coordinator | Yes |

## Standards

Reviewed c97e4ad283d778c0daca5cf33da11e0f904546dd...fb52c21. Fixed during iteration: extracted confirmed_merge to keep read_pulls within the lint limit, replaced dropped load errors and test fs::write. Existing routing, store writer, hold observation and ticket matching reused; no new workflow, lint exemptions, unused helpers or kit qualifications. No open findings or declined items.

## Spec

No open findings. As approved by t1fx: Ticket and Record have no terminal field. 09dd7aafa8ce3e3bfde18d397d659764331220e8 records nonempty HC_TERMINAL_ID only after a new ticket publishes, under the existing writer lock in <git common dir>/docket/filers/ID. No hc lookup. The background wake filters after resolving the live route, not before owner notifications. It removes each hint on first handling, including for another recipient, and main-checkout close cleans unused hints. I/O is best effort.

fb52c2110948c4c4719663de4cdebee2d92226b9 uses a fresh checkout snapshot on confirmed merge and the previous listing's ticket_hint. Neither the forge state nor approval recipient proves who ran gh. The approved proxy is hold.by with a unique matching URL hold on that ticket. Both approval/merge completion orders use the same holder. Watched, unlinked, ambiguous, unavailable and nonmatching cases retain normal routing. Declined: actual actor attribution beyond that proxy; unavailable in these records.

## Red → green

Before each fix, filing_terminal recorded `send --json --if working t99 [docket] needs your decision in Go: test-oel` instead of silence; held_merge saw `alpha #7 is merged.` once instead of zero alongside the expected approval. Focused run after fixes: 7 passed, 0 failed (including existing approved_merge, watched_merge_stays_with_the_approval_recipient and new_decision_batch). Fake hc and gh only; no live windows or test terminals started.

## Risk

Proof level 4: suppression needs a positive address match, not merely the existence of records. `mixed_filing_terminal ... ok` keeps the corrupt-hint ID; `other_filing_terminal ... ok` delivers to a different coordinator; `filing_terminal ... ok` preserves ready; `held_merge ... ok` keeps approval and sends for another holder or URL. `new_decision_batch ... ok` verifies no hints without Herdr and intact owner batch. No ticket, wire, config or approval record format change. The new Repository helper consumes only valid ticket IDs in the local hint folder.

Residual: pulls.rs:284 cannot distinguish an outside merge while the same matching hold remains active; the recipient would miss that update. Conversely a released hold or lost hint costs an extra wake. No open Critical/Important findings; no other declined items.

## Try it

In this worktree run `CARGO_BUILD_JOBS=2 RUST_TEST_THREADS=3 nice -n 19 cargo test -p docket-window --locked -- filing_terminal held_merge approved_merge new_decision_batch watched_merge`. Expect seven passes. These use disposable checkouts and exercise the window's actual wake path without touching live tickets. No browser preview applies.

## Not verified

No real Herdr delivery, live GitHub merge or owner UI session. No forced scheduling of both race orders. No publication or install; coordinator owns those steps.

## Final gate

`git merge --ff-only origin/feat/docket-dnc.37.3-split-desk`: already up to date (c97e4ad). `CARGO_BUILD_JOBS=2 RUST_TEST_THREADS=3 nice -n 19 scripts/gate.sh` exited 0 at fb52c21. Full log: `/tmp/docket-79v3-gate.log`. 953 Rust passes across all gate invocations, zero failures, including 580 window tests. CLI fixture emitted missing evidence/recommendation warnings; no compile warnings.

```text
advisories ok, bans ok, licenses ok, sources ok
lint floor ok (68 entries, 6 crates)
text guard ok (961 tests, 0 expectations)
Ran 10 tests in 0.289s
OK
Ran 3 tests in 0.000s
OK
```

Main checkout `docket check`: valid, no errors, 42 existing warnings. `git diff --check` clean; `git status --porcelain` empty. No build work remaining. Standards, Spec, Risk: no open findings requiring changes.
