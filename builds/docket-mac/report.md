# Build report: docket-mac

## What changed

The updater passes `-i` when it sends a check-in. Both updater calls use `scripts/updater_hc.py` to decode `hc exec --json` stdout and stderr. A malformed receipt takes the existing rejection path. A bad check-in reply is logged without discarding the schedule status or marking the desktop offline.

The test fakes now match `hc`'s argument and stream format. The live test extends the dispatch contract from `sk-d0k`, tested with `hc 0.1.23`. It skips only if `hc` is absent and does not start a terminal or use a remote machine.

## Evidence

- **Reproduction:** With real local `hc 0.1.23`, piping into `hc exec --json -- docket updater check-in --json` without `-i` gave the child `EOF while parsing a value`. The local shell probe confirmed that `-i` delivered the made-up input and that both streams were base64.
- **RED:** `timeout 20 python3 -B -m unittest discover -s scripts -p test_checkins.py -v` ran five tests. The live check failed on stdout (`''` instead of `b'received: made-up-payload\n'`) and stderr (`'ZGlhZ25vc3RpYwo='` instead of `b'diagnostic\n'`).
- **GREEN:** The same command passed all five tests, including the live check. `timeout 600 nice -n 19 env DOCKET_TEST_CLI=~/.cargo/bin/docket python3 -B scripts/updater_checks.py` passed all 38 tests.
- **Real Docket smoke:** The production transport ran the installed CLI through local `hc exec` with scratch `XDG_DATA_HOME`. The check-in ack was `accepted`, `docket updater check-ins --json` listed exactly one machine, and `docket install-receipt --json` read the scratch receipt at generation 1.
- **Ticket validation:** `docket check` in the ticket checkout returned `valid: true` with existing warnings.

## Review notes

### Standards

Ready. One transport owns the shared wire parsing. The callers keep their separate payload and error handling. No state transitions, suppressions, or unrelated cleanup were added. No findings.

### Spec

Ready for the Mac check. The live test exercises both stdin modes and both streams. The receipt and check-in tests cover bad replies. The existing window is unchanged. No findings in the Linux build. The enrolled Mac, launchd poll, and real footer count remain unverified.

### Risk

Ready. The safety fact is that real `hc` carries the same application bytes once the updater sets `-i` and decodes the envelope. Level 4 proof: the local smoke wrote and read a scratch Docket registry and parsed a receipt. Rollout tests kept the prior installation on offline or rejected receipts and retried queued failures after reconnection. No persistence format, identity check, or receipt history rule changed. The remaining check is the live Mac-to-desktop route.

## Commits and final gate

- Fix: `400170d9bd3b7bb40b7fcfa597f237f04f3dbdcc`.
- Passing head: `9c39e44177038865a173452c92d8cead4cd2f3e0`, with integration tip `c22fcdb2ff331906118d90556d1d5f88254671a4` merged. Neither integration merge changed the five updater files in the fix.

```sh
cd ~/dev/utils/docket
timeout 6000 python3 ~/.agents/skills/dispatch/scripts/closeout.py gate docket-mac --gate-timeout 5400 --gate 'nice -n 19 env CARGO_BUILD_JOBS=3 RUST_TEST_THREADS=3 scripts/gate.sh'
```

Herdr `t4jh` exited 0: `check_gate docket-mac: ok` and `gates fix/docket-mac-checkin: ok`. The receipt in `builds/docket-mac/gates.json` records that exact gate command and head. The first run (`t4fx`) reached workspace tests after it waited 930 seconds for a slot, then timed out. The second (`t4hp`) was canceled while it waited for a slot, at the coordinator's direction, after the integration tip moved. No test failure was reported in either run. No test agent terminals or scratch windows were started.

## Mac verification for the coordinator

After pushing the passing head, run these commands from an isolated Docket checkout at that head on the enrolled Mac. Run the live poll only while the desktop has a published install receipt for the named integration branch.

```sh
git rev-parse HEAD
hc --version
python3 -B -m unittest discover -s scripts -p test_checkins.py -v
git fetch origin feat/docket-dnc.37.3-split-desk
python3 -B scripts/updater_schedule.py --trigger timer --source "$PWD" \
  --ref refs/remotes/origin/feat/docket-dnc.37.3-split-desk \
  --cli "$(command -v docket)" --hc "$(command -v hc)"
python3 -m json.tool "$HOME/.local/share/docket/updater/schedule-status.json"
```

Check that `test_local_exec_stdio_contract` passes without a skip and that the poll status is not `offline` or `rejected`. On the desktop, run `docket updater check-ins --json` and confirm the enrolled Mac's alias appears. Confirm the window footer counts the Mac.
