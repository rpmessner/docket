# Work approvals: Compact lines

Work approvals now shows the nearest epic and its progress, direct waits and unblocks, the current build queue, and recorded origin under the ticket header. Proposal answers still use the full card width, with a 12px gap above them. Standalone tickets skip the epic and dependency lines. Approve, Keep in Backlog, Move to Backlog, and Approved state words are unchanged.

Local rows use the epic graph’s immediate-child counts and the existing ranked slot reading. A queued ticket shows its actual place; an unapproved ticket shows the current waiting/free counts. Paired rows show facts the existing snapshot can verify, not invented totals or queue positions. Origin names the recorded source ticket and labels the filing date as `Filed`; it does not infer an author from notes or infer origin from an Inbox link.

Commit: `dbf044311dfa0cf7b4eea04e3de6a020ca0a66c1`. Local merge of cached `origin/main` was already up to date. The worktree is clean. No push or PR.

## Evidence

Captured: f8e364126ac4675e58befc9342632ba623d49a88 dbf044311dfa0cf7b4eea04e3de6a020ca0a66c1

`builds/docket-c9s.3/evidence/manifest.json` lists four matched before/after pairs: collapsed rows and open proposal, at 1198 dark and 658 light. The three extras show a standalone row and long values at both widths. These are native captures from private headless Sway with made-up data. The crops show the same ticket on both sides, full answers under the facts, and wrapped values with no horizontal clipping. No scratch window remains.

- RED: the epic, direct dependency, queue and origin assertions each failed on the missing rendered fact before their change. The wrap test failed the height assertion with wrapping disabled; it passed after restoring wrapping.
- GREEN: 26 focused window checks passed, including the five new context tests and the existing approval, proposal, ledger, wake and paired-work paths. Strict window Clippy passed. `docket check` in the main checkout returned valid, with 49 advisory warnings and no errors.

## Review notes

**Standards — ready.** Facts are a read-only view projection. No new transitions, lint exceptions, or protected changes. Fixed the candidate’s lint findings and updated pointer tests that had assumed the old row height: they now scroll to their original targets. Kept the existing visibility and action assertions.

**Spec — ready.** The five new tests check the nearest epic and direct progress, active direct edges, actual queue place versus current counts, recorded origin, and wrapping. The existing proposal tests pass with the added facts. Native captures confirm the approved alignment and the 12px separation. Live pairing was not exercised; paired rendering was tested with the existing studio fixture.

**Risk — no separate axis required.** No persistence, wire format, action handler, public API, shared config, or concurrency change.

## Follow-ups for the coordinator to file

1. Queue forecast: a read-only admission preview could show where an unapproved ticket would enter the line. It should never imply a reservation.
2. Provenance: add an explicit record of who raised the ticket, from what source, and when. A filing date or linked Inbox message does not answer that reliably.

## Try it

In the build worktree, run the private native fixture below. It opens Work approvals, expands **Stop duplicate webhook retries**, saves a capture, and closes the window. Look for the Epic, Waits on, Unblocks, Queue and Origin lines above the full-width answers.

```sh
python3 .pi/capture-context.py target/debug/docket after 658 .pi/click --tab 510 136 --tab 440 337 --tab 575 185 --proposal 39 428
```

Output: `.pi/capture/proposal-658-light-after.png`. The script seeds a temporary ticket repo. No preview service, URL, database, walkthrough JSON, or browser recording applies to this native check.

## Final gate

Ran in Herdr `t6s4` from the main checkout:

```sh
timeout 7500 python3 ~/.agents/skills/dispatch/scripts/closeout.py gate docket-c9s.3 --gate-timeout 7200 --gate 'nice -n 19 env CARGO_BUILD_JOBS=3 RUST_TEST_THREADS=3 scripts/gate.sh'
```

```text
check_gate docket-c9s.3: ok
gates feat/docket-c9s.3-work-context: ok
```

Exit 0. `builds/docket-c9s.3/gates.json` records the single listed gate, `nice -n 19 env CARGO_BUILD_JOBS=3 RUST_TEST_THREADS=3 scripts/gate.sh`, passing HEAD `dbf044311dfa0cf7b4eea04e3de6a020ca0a66c1`. No test-agent sessions were launched.
