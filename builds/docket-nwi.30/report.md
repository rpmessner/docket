# docket-nwi.30: Reuse unchanged window slot ranks

## What changed

The 3-second window poll reuses validated ticket snapshots when the ticket and steering files have the same identity, size, and change times. It uses the normal load path if it cannot establish a stable snapshot. This check detects in-place edits as well as replaced files.

Each poll still reads current Herdr builds, holds and owner decisions, Git collision evidence, and any report rounds the history calls for. Under the machine lock, the window reuses the previous rank only if the normalized rank inputs and history revision match. The previous rank must have written no history lines, and no grant or roster deadline may have passed. A reused result sends no notices. Coordinator actions, rank policy, history format, and poll intervals are unchanged.

Merge this branch **after #485**. The stack merge is `c7d61c2e`; the change commit is `2e657c605eabe6d522fe7c3130552cfb1223235a`.

## Evidence

The private headless Sway probe ran the unoptimized binaries against 300 tickets, 8.42 MB of wait history, fake `gh` and `hc`, and no owner window. CPU is the percentage of one core spent on Docket's background threads. It excludes the main thread and child processes.

| 65-second idle sample | Ranked slots on | Ranked slots off | Ranking gap | Ticket-body reads with slots on |
| --- | ---: | ---: | ---: | ---: |
| #485 baseline (`t536`) | 5.21% | 3.72% | 1.49 points | 6,000 |
| Final build (`t54d`) | 4.63% | 3.75% | 0.88 points | 0 |

The final sample recorded 21 ranked polls and no history reads during the measurement. The baseline recorded 20 ranked polls. The three pull listings and six remote overview calls ran in both samples. An earlier candidate pair (`t53q`) put the gap at 0.32 points with zero ticket-body reads. The CPU result is a spot check, not a release-build benchmark. The direct trace shows which work disappeared; live queries and Git checks still run.

Reproduce from the build checkout. `/tmp/docket-nwi30-probe.py` is the #485 probe with an explicit private `HC_SOCKET` added.

```sh
PROBE_IDLE_ONLY=1 PROBE_TRACE=1 python3 /tmp/docket-nwi30-probe.py target/debug/docket 65 lost
PROBE_IDLE_ONLY=1 PROBE_TRACE=1 PROBE_NO_SLOTS=1 python3 /tmp/docket-nwi30-probe.py target/debug/docket 65 lost
```

All eight focused tests passed in `t543` with the test process isolated from live Herdr. The unchanged-input test first failed in `t53b` because the second poll loaded the same ticket again. The tests exercise an in-place ticket edit, a new hold, a new Herdr build, another reader's history append, a changed limit, and the exact expiry of guaranteed and lent grants. Removing the deadline check made both expiry tests fail on the old grant count in `t542`. Restoring the check made both pass.

## Review notes

- **Standards.** Reviewed `40833877aa09603d4933ec455ff2bb578aa23583...HEAD` and separated the #485 stack from this ticket's changes. Fixed Clippy findings in the filesystem reads and test fixture. The window owns the memo in its existing poll loop. The slot lifecycle still uses the existing state machine. No open Critical or Important findings.
- **Spec.** Zero steady-state ticket reads in the private probe. Both the 3-second cadence and the next-poll grant changes are covered. Both kinds of grant expire at the existing rounded-clock boundary. No UI changes. No open Critical or Important findings.
- **Risk.** The load-bearing check is that a result is reusable only for the same locked history revision and fresh normalized inputs, before its deadline. The history append, Herdr build, hold, limits, and expiry tests exercise the real reader or rank and fail on a stale result. Only a rank without new history lines can enter the memo. The CLI's coordinator path never uses the memo. No open Critical or Important findings in the change itself.

## Remaining work and limits

- Keep test runs isolated until docket-nwi.31 lands. Before the coordinator's warning, these fixtures exercised the existing live notifier; docket-nwi.31 traced the seven `app-1` notices to those runs. After the warning, all tests and the final gate used an isolated `XDG_RUNTIME_DIR` and `HC_SOCKET` with no real `hc` on `PATH`. The notifier is unchanged here. When integrating with docket-nwi.31, pass its no-op or recording notifier to these fixtures and gate the combined head.
- Native macOS, the installed release build, and the owner's window were not measured. Linked or unreadable checkouts can fall back to full validation. Cross-checkout hold lookups still use their existing read path and were not in the idle benchmark.
- The private Sway and Docket processes exited. No preview units or Pi test sessions were started.

## Final gate

`docket check` in the main checkout returned `valid: true` and no errors, with existing integration and unpublished-ticket warnings. The cached integration tip `40833877aa09603d4933ec455ff2bb578aa23583` is an ancestor of the passing head. The build worktree is clean.

```sh
cd ~/dev/utils/docket
timeout 6000 python3 ~/.agents/skills/dispatch/scripts/closeout.py gate docket-nwi.30 --gate-timeout 5400 --gate 'nice -n 19 env CARGO_BUILD_JOBS=3 RUST_TEST_THREADS=3 PATH=/usr/bin:/bin:$HOME/.cargo/bin XDG_RUNTIME_DIR=/tmp/docket-nwi30-gate.bcsgpG HC_SOCKET=/tmp/docket-nwi30-gate.bcsgpG/no-hc.sock scripts/gate.sh'
```

`t544` exited 0 with `check_gate docket-nwi.30: ok` and `gates fix/docket-nwi.30-rank-unchanged: ok`. `builds/docket-nwi.30/gates.json` records the exact gate command and passing head `2e657c605eabe6d522fe7c3130552cfb1223235a`.
