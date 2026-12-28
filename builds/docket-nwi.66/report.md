# docket-nwi.66: first-week grant lapses

Added `notes/2026-12-27-research-slot-grant-lapses.md` in commit `ecd145569f98376f8d4a313e49d4a6e556670c8d`. The note accounts for each of the 22 recorded lapses and gives its grant time, deadline, lapse time, and next pause-lifting project read. No runtime, configuration, ticket-state, or slot-record changes.

## Findings

- **Three launch blockers.** A prepared design round got a `new` grant. Two step-up rounds encountered runner credit or incompatible relaunch commands. The coordinator logs give the blockers but do not prove notice delivery.
- **Five grants for work that no longer needed a worker.** One resume was intentionally left unused after the report was accepted. Three fix grants followed manual conflict resolution and republish for the same ticket. One fix grant lapsed during a documented coordinator takeover.
- **One reopen with no recorded start.** The coordinator reopened a stopped session 14 seconds after grant, but the slot journal recorded a lapse. The retained data cannot tell whether a qualifying turn ran.
- **Thirteen unknown.** Other launches or a coordinator handoff overlap several grant windows, but this does not prove why those grants went unused. The earliest fix lapse on the repeated ticket precedes the recorded republish and is also unknown.
- **No retained Herdr delivery receipt for any of the 22.** The note distinguishes awareness through launcher or loop activity from notice delivery. A `seen` history row lifts a project pause; it is not acknowledgement of a specific offer.
- **Three separate Backlog withdrawals after cutoff.** The post-cutoff copy and ticket deferral notes confirm `.63`, `.64`, and `.65` all had grants that `left` before ten minutes; each later redeemed a fresh grant. None was a lapse.

## Proposed follow-ups

1. Record grant-ID-linked route results, coordinator reads that return grants, and launcher attempts or pre-redemption refusals. Use those to measure delivery and response separately before changing the ten-minute expiry or retrying ambiguous sends.
2. Verify the existing sk-xr6.91 republish cleanup. Check whether accepting a report or taking over a fix can still leave a stale finishing ask to regrant.
3. Check the design-label mismatch and verify the existing sk-xr6.97 fallback on a fresh step-up with a limited runner and existing report. Investigate which turn evidence a reopened `resume` needs before calling an idle reopen a start.

## Verification

- Ran the note's embedded replay and checked every table time against the same read-only snapshot as docket-nwi.22 and docket-nwi.63. The SHA-256 matched `136425aa5042690532fe6e974fc3196fddfdee44d39f0443678491cf80e34133`. `python3 verify-note.py <note>` from the private scratch directory confirmed 22/22 main rows, the evidence group counts, and 3/3 post-cutoff withdrawals and redemptions. The copies and verifier are in `/var/tmp/docket-nwi.66-grant-lapses/`.
- Checked the affected tickets' coordinator loop records and targeted logs from other tickets for the overlapping launch and handoff windows. Main-checkout `docket check` returned `valid: true`, zero errors, and seven ticket-state warnings. `git diff --check 3b2a074c235abd938ca3ba306c6e18086bc645a3...HEAD` passed. The worktree is clean.
- No browser, preview, or interactive test sessions. Gate terminal `t9jh` finished with exit 0; it was the only child terminal.

## Final gate

```sh
cd ~/dev/utils/docket && timeout 7500 python3 ~/.agents/skills/dispatch/scripts/closeout.py gate docket-nwi.66 --gate-timeout 7200 --gate 'nice -n 19 env CARGO_BUILD_JOBS=3 RUST_TEST_THREADS=3 scripts/gate.sh'
```

The exact recorded gate command list contains one command: `nice -n 19 env CARGO_BUILD_JOBS=3 RUST_TEST_THREADS=3 scripts/gate.sh`. Passing HEAD: `ecd145569f98376f8d4a313e49d4a6e556670c8d`. Receipt: `~/dev/utils/docket/builds/docket-nwi.66/gates.json`.

```text
check_gate docket-nwi.66: ok
gate: slot 2 of 3 after 1308s wait
gate: fmt 2s
gate: clippy 81s
gate: no-desktop 24s
gate: test 723s
gate: deny 1s
gate: lint-floor 0s
gate: guard-text 1s
gate: script-tests 28s
gate: mac-tests 0s
gate: total 2168s (including slot wait)
gates research/docket-nwi.66-grant-lapses: ok
```

## Review notes

- **Standards:** Ready; no Critical, Important, or Minor findings on the note-only diff. Used the docket-allocated note path and excluded machine names, private work-project identifiers, and private paths. Runtime and verification policy are outside this diff.
- **Spec:** Ready; no open findings. All 22 recorded lapses have a matched grant, deadline, outcome, and evidence or an explicit unknown. The three later Backlog withdrawals are counted separately. No historical read or notice receipt is inferred from a grant, unrelated activity, or pause lift. Live fixes are out of scope; historical notice delivery and the missing resume turn remain unverified because those observations were not retained.
- **Risk:** No runtime risk axis triggered. The branch does not change persistence, wire formats, public APIs, shared configuration, or concurrency.
