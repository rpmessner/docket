# Build report: docket-e7x.2

## What changed

- `scripts/bootstrap --enroll --desktop NAME` looks up the named desktop in `hc machine ls --json` and shows its Herdr name and ID, the Mac's alias, and the canonical Git source before asking for consent. It prompts for the alias if `--alias` is omitted. It won't guess the desktop or accept an ID that disagrees with Herdr.
- Enrollment after consent records the absolute `hc` path and prepares a private bare mirror of the canonical Docket repository. It leaves the owner's checkout alone. The LaunchAgent and systemd services pass `--hc`, `--source`, and `--fetch-remote`. Passing the absolute executable keeps launchd's default PATH intact and preserves Herdr's install symlink across upgrades.
- The poller reports missing desktop, alias, `hc`, or source separately. Genuine `MalformedReceipt` errors still reject the receipt, but now leave the exact reason in `schedule-status.json` and stderr. A successful poll clears `last_error`. This includes the behavior requested by docket-e7x.1.

## Evidence

- RED: The bootstrap fixture initially failed because `--alias` was unknown and the source test found no mirror. The Linux unit test found no `--hc` or source args. The old poller reported missing desktop as `rejected`, missing alias as `current` without a check-in, and missing `hc`/source as `offline`. The off-history fixture had no `last_error`.
- GREEN: `timeout 600 nice -n 19 env PYTHONPATH=scripts DOCKET_TEST_CLI="$HOME/.cargo/bin/docket" python3 -B -m unittest test_enrollment updater_checks` passed 47 tests. The end-to-end fixture ran the generated LaunchAgent command under `/usr/bin:/bin:/usr/sbin:/sbin`, fetched deleted local refs from a fixture upstream, consumed a fake Herdr receipt, and submitted a check-in to a real Docket CLI backed by a scratch desktop registry. That registry listed exactly `fixture-mac` at `current`. Removing the persisted alias made that test fail with `missing machine alias`.
- `timeout 600 nice -n 19 python3 -B -m unittest discover -s scripts/mac` passed 29 tests after updating the Mac check command transcript. `bash -n scripts/mac/check.sh`, `git diff --check`, and `docket check` passed; docket listed existing ticket and branch warnings.

## Review notes

- **Standards — Ready.** The existing schedule machine and transitions are unchanged. New work is local setup, argument wiring, and diagnostics. Fixed the Mac check transcript fixture after the first gate found four failures. No open Critical or Important findings.
- **Spec — Ready for live Mac verification.** Consent, explicit desktop choice, alias validation, reduced PATH, accepted check-in, and rejection diagnostics are verified in scratch fixtures. No window changes. The fixture starts with a matching installed generation; it does not test a fresh unattended Mac build, real launchd/Herdr routing, or the live footer.
- **Risk — Ready.** Level 4 proof: the installed job replenished the recorded mirror from its configured remote and the real desktop registry accepted a check-in; the off-history fixture still rejected the revision and left the pending generation available for a later valid receipt. Receipt fields, checked refs (`main` and `integration`), identity and replay checks, and the check-in wire format are unchanged. Do not run older bootstrap scripts against the new enrollment: those scripts rejected unknown enrollment keys. No live updater was changed.

## Commits and final gate

- `a56bf087320a1d572c542294158872e32a850d60` — enrollment, scheduling, and diagnostics.
- `9c3b935eebf87e6b7e0531760423003364cb0bc8` — Mac check transcript fix; passing HEAD.
- The cached integration tip `40833877aa09603d4933ec455ff2bb578aa23583` was already the branch base. No fetch or merge was needed.

```sh
cd ~/dev/utils/docket
timeout 6000 python3 ~/.agents/skills/dispatch/scripts/closeout.py gate docket-e7x.2 --gate-timeout 5400 --gate 'nice -n 19 env CARGO_BUILD_JOBS=3 RUST_TEST_THREADS=3 scripts/gate.sh'
```

Gate terminal `t4x0` exited 0: `check_gate docket-e7x.2: ok` and `gates fix/docket-e7x.2-mac-enroll: ok`. `builds/docket-e7x.2/gates.json` pins the command and passing HEAD. The first gate (`t4wh`) reached `mac-tests` and failed on the old transcript fixture; see `gate-fail-1.log`. No scratch agent sessions, previews, or windows were started.

## Try it

**Preconditions for the owner step:** On the desktop, #416 must put the desktop install in published `main` history, and docket-39o must publish a fresh successful install receipt. Check `docket install-receipt --json` there before enrolling. On work_mac, use your existing clean Docket checkout updated to include this fix. It runs the setup script; don't point the updater at the checkout. Enrollment prepares its own canonical mirror. No browser preview or walkthrough applies.

On work_mac, from the updated checkout:

1. Run `hc machine ls --json`. Verify the desktop's Herdr name and ID. The next commands assume its name is `desktop`; substitute the listed name if different.
2. Run `scripts/bootstrap --revoke`. Expect `Automatic updates not enabled`. This removes the old schedule, not the installed Docket CLI or app.
3. Run `scripts/bootstrap --enroll --desktop desktop`. Enter the alias you want on the desktop (for example, `work_mac`). Check the printed name, ID, alias and canonical source before typing `enroll`. Expect `Enrolled for automatic updates`. This also installs the replacement LaunchAgent; no plist editing, manual poll, or app reinstall is needed for check-in.
4. Run `scripts/bootstrap --check`. Expect `Enrolled for automatic updates`. The LaunchAgent runs at load and every five minutes. After an interval, run `cd ~/.local/share/docket/updater` and then `python3 -m json.tool schedule-status.json`. There should be no missing-prerequisite status, `offline`, or `rejected`. If anything fails, report the status and `last_error` only; don't send full logs or local paths. A check-in can report a build failure; an accepted check-in does not by itself prove the Mac upgraded.
5. On the desktop, run `docket updater check-ins --json`. Confirm the chosen alias appears with a fresh timestamp, then confirm the window footer counts the Mac.

**Remaining verification:** The coordinator's isolated Mac check can run `scripts/mac/check.sh` or the focused enrollment/updater tests against an existing CLI in a scratch home. Only the owner should run the live re-enrollment and confirm the footer. If the Mac reports `retry` at the build stage, check the launchd toolchain separately; this slice pins `hc`, not Cargo/Rust.
