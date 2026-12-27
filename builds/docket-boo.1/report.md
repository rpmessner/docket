# docket-boo.1: Ticket state

`docket_core::ticket_state::decide` is the shared decision point. `docket ticket-state` reads the current project's main checkout. `docket ticket-state --all-projects --json` reads all configured projects, including parked ones, from any directory. It lists open epics and tickets, including Backlog. Existing views, `ready`, `stalled`, and dispatch output are unchanged.

## Command contract

```json
{
  "observed_at": "2026-12-27T05:37:13Z",
  "herdr": {
    "status": "fresh",
    "last_observed_at": "2026-12-27T05:37:10Z",
    "age_seconds": 3
  },
  "slot_history_error": null,
  "projects": [{
    "root": "/example/docket",
    "error": null,
    "warnings": [],
    "tickets": [{
      "id": "docket-boo.2",
      "title": "Pull requests and the start order in the ticket state",
      "backlog": false,
      "state": "blocked",
      "reason": "Waiting for another ticket",
      "cause": {"kind": "ticket", "id": "docket-boo.1"},
      "started_at": null,
      "age_seconds": null,
      "round": null
    }]
  }]
}
```

`state` is `building`, `finishing_up`, `on_deck`, `blocked`, `stuck`, or `needs_approval`. Backlog has `backlog: true` and `state: null`. The shared function also returns `done`, but the command omits closed tickets. `cause` is nullable: `owner` and `other` have no extra key, `ticket`, `question`, and `step` carry `id`, and `date` carries `at`. A failed project read returns its `error` and an empty ticket list without dropping other projects. A cold Herdr outage returns `unavailable` with both last-observation fields null. A long-running caller can supply the last Herdr reading and its timestamp to the core function. The CLI stores no answer between processes.

## Case table

The decision table follows `docs/specs/home.md` in order. `crates/docket-core/src/ticket_state/tests.rs` tests these rows and the neighboring overlaps.

| Spec row | What the tests check |
| --- | --- |
| 1–3 | Closure wins over unreadable evidence. Backlog wins over an unreadable hold. Both unreadable record kinds block; an unreadable question wins over a working build. |
| 4–6 | Working wins over an open wait unless a check is overdue. An open wait wins over failure. Failure wins over a report. Death, prompt, usage limit, running check, and queued check have distinct reasons. The check is overdue only after 45 minutes. |
| 12–13 | An ended build waits for review. The earlier of the recorded slot release and report filing starts the 30-minute clock. Review takes precedence once it starts. Its 2-hour clock starts at the latest saved activity and cannot stall an active agent or a running test pass. An ended loop without a closure is subject to the same row 13 rules. |
| 14–16 | Missing owner approval precedes planning. A real blocker precedes the planning reason, and a dependency precedes a bare claim. |
| 17–18 | A claim is Starting until 30 minutes from recorded selection, then Stuck. No claim or other evidence gives Not in line yet. |

The tests also cover missing clock starts, the saved cause, stage time and round, and the age of a last Herdr answer. During silence the last reading preserves a running, failed, overdue-check, or ended answer. A cold read does not turn missing live evidence into Stuck.

## Evidence

- The first run of `cargo test -p docket-core --lib --locked ticket_state::tests` failed its table, clock, and Herdr assertions against the stub. The final focused run passed six tests. `cargo test -p docket-cli --no-default-features --locked --test ticket_state` first failed because the command did not exist. Both tests now pass. The repeat-run test uses a recording Herdr client and saved release evidence. It checks that both invocations leave the history byte-for-byte intact, create no cache or lock file, and never issue a Herdr write command.
- `target/debug/docket ticket-state --all-projects --json` returned 165 open rows across eight real projects with no read errors or warnings. The one-project command returned 49 docket rows. `docket show` confirmed `docket-boo.1` in build, and the command returned Building with stage time and round 1. `docket-boo.2` named `docket-boo.1` as its unresolved blocker. `docket-075` was closed and absent. `docket-aig` appeared in Backlog without a state.
- `docket-m0e`, `docket-n0r.13`, and `docket-n0r.15` returned Finishing up with `At merge approval stage`, consistent with their saved stage. Until docket-boo.2, an open PR follows whichever non-PR row applies. A recorded merge-approval stage normally falls to row 13, including its inactivity clock. The command does not infer PR permission or say that the PR is still waiting for the owner's approval. If there is no saved stage, a PR alone has no effect.
- Running the real one-project command with `HC_SOCKET=/var/tmp/docket-boo.1-no-herdr.sock` returned `unavailable`, no last answer, and no Stuck tickets. `docket-boo.1` became Starting from its saved claim, not Stuck.
- `docket check` in the main checkout returned `valid: true` with no errors. The working tree is clean.

## Scratch Board baseline

Ran `dbus-run-session -- nice -n 19 python3 /var/tmp/docket-boo.1-board-baseline.py` with the installed docket at `d02f13f66a3dc0b55b537eb8b63d813c083ed621`. Private headless Sway used a 1276 × 692 Docket window, a separate runtime, state, and data directory, and an unavailable Herdr socket. The history copy was 686,971,338 bytes. Its replay checkpoint was 79,524,046 bytes. The copied install receipt was 86 bytes.

The timer stopped when `docket ui send all-projects` returned Dashboard state with eight loaded projects. Cold includes process launch and the first project load. Warm starts on the docket project after switching back from All projects. Both ran `ui send board` and then `ui send all-projects`. These are control-response measurements, not first-paint times. The OS file cache was not dropped.

- Cold: 1,708.7, 1,641.7, and 1,797.1 ms. Median 1,708.7 ms.
- Warm: 38.6, 35.0, 44.3, 41.5, 39.4, and 42.4 ms. Median 40.45 ms.
- Linux 7.3.10, Ryzen 7 9800X3D, 16 logical CPUs. Load averages during samples ranged from 15.81–16.05, 17.54–17.62, and 19.07–19.10 over one, five, and fifteen minutes. Other builds were running. The owner's window was neither driven nor restarted. No scratch window remains.

The live debug CLI run took 9.04 s with Herdr and the real slot history. That run is not comparable to the scratch Board baseline. Home's performance comparison is still due when Home exists.

## Review notes

- Standards. The first gate caught missing parser-catalog coverage. The second caught the catalog test's length limit. Both were fixed without changing the parser's behavior. The new decision table uses `docket_fsm`. The CLI reads evidence and formats the answer without assigning states of its own. No open findings.
- Spec. Checked the owned rows, boundary times, missing times, last Herdr reading, both CLI scopes, and the no-write test. PRs, slot ranking and lapsed grants, real test-pass records, and view wiring are later work. No open findings in this slice.
- Risk. The slot replay code reads the same data in its existing write-capable callers. The new command takes the passive entry point, which can read a checkpoint without saving one. The repeat-run test exercised the compiled CLI against a history large enough to trigger an ordinary checkpoint write. The slot capacity and lock verification suite passed. Existing command JSON and window code did not change. No open findings.

## Final gates

Passing HEAD: `d38d5287ffb87d91a7b3aa93db3a1ced87991397`. Earlier commits: `5d4bdc11` (implementation) and `bc3c15eb` (catalog tests). Recorded in `~/dev/utils/docket/builds/docket-boo.1/gates.json`.

```sh
cd ~/dev/utils/docket
timeout 7500 python3 ~/.agents/skills/dispatch/scripts/closeout.py gate docket-boo.1 \
  --gate-timeout 7200 \
  --gate 'nice -n 19 env CARGO_BUILD_JOBS=3 RUST_TEST_THREADS=3 scripts/gate.sh' \
  --gate 'timeout 900 bash .agents/skills/verify-slots/verify-slots.sh'
```

Both commands exited 0. The workspace gate took 549 s and passed format, clippy, no-desktop build, workspace tests, dependency checks, both guards, and both Python test groups. Final terminal output: `gates feat/docket-boo.1-ticket-state: ok`.

Herdr terminals, all exited: `t93n`, `t93t`, `t941`, `t94b`, `t94f`, `t94g`, `t94n`, `t94s`, `t94v`, `t94x`, `t94z`, `t952`, `t954`, `t956`, `t958`, `t95b`. No child agents ran.
