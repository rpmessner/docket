# Mac updater: Cargo, enrollment, and downgrade protection

Covers `docket-e7x.4` and `docket-e7x.7`. Passing HEAD: `8b093680885b9e17c2ce651e679aec8561be7fa3`. The branch includes `d1a36e4a` (Cargo, logging, and alias), `11dd997d` (merge of main at `0aa4437c`, retaining the consumer preflight), `452424a7` (Mac ancestry and hand-install status), and `8b093680` (notice deduplication across prerequisite errors). Nothing was published or run on a Mac.

## What changed

- Mac enrollment records the absolute Cargo executable link without resolving its target. The scheduled updater reads the link from the private grant. The LaunchAgent keeps its default PATH, the consumer preflight still runs before Cargo, and the install command and destinations are unchanged.
- A failed build command writes its command, exit or spawn error, and stderr to `schedule.err.log`. The updater removes the enrollment token, recognized environment secrets, and credentials in HTTP URLs and headers. The desktop still receives stage `failed`, error `build`.
- Before building or adopting its first Mac generation, the updater checks the installed app's `DocketCommit` against the pinned Git source. The target may be the same commit or a descendant. An older or unrelated target names both commits and stops. If Git cannot verify the history, the updater stops. Linux migration and managed-to-managed generation policy are unchanged.
- If the CLI no longer matches enrollment, the updater identifies a hand install only when the signed Docket app and CLI executable match. It does not execute the unreviewed CLI. The local `schedule-status.json` reports `hand install`, and stderr gives recovery instructions once per enrollment, even across offline polls and prerequisite errors. This stop does not produce a failed check-in or add a remote or Rust state.

## Terminal text

- Alias prompt: `Name for this machine (not the pinned desktop):`
- Alias refusal: `The alias names this machine, not the pinned desktop. Choose a different alias.`
- `--check` for a legacy alias collision: `The alias matches the pinned desktop. Run scripts/bootstrap --revoke and enroll again with this machine’s own name.`
- Cargo absent at enrollment: `Cannot enroll: cargo not found on PATH. Install Rust or fix PATH and retry.`
- Older Mac grant, in `--check` and scheduled stderr: `This enrollment predates the recorded Cargo path. Run scripts/bootstrap --revoke and enroll again.`
- Hand-install recovery: `Found a hand install at <installed revision>. Run scripts/bootstrap --revoke and enroll again to hand it back to the updater.` When ancestry also fails, the diagnostic names the installed and target revisions before the recovery sentence.

## Evidence and final gate

- Before the Cargo fix, the plist-driven scratch poll on `/usr/bin:/bin:/usr/sbin:/sbin` reported `retry` and `failure_stage: build` without reaching Cargo. After the fix, the same poll reached the locked Cargo install after the enrollment-time symlink changed targets. On the failure path, the command was missing from the original log. The new test finds the command and error, confirms credential redaction, and reads `failed`/`build` from the desktop check-in store.
- Both alias regressions failed first: enrollment accepted the desktop's name, and `--check` accepted an existing collision. The enrollment tests now pass for the prompt, `--alias`, legacy guidance, and missing Cargo.
- Before the ancestry check, the scratch Mac rollout returned `Current` when offered an ancestor of the reviewed install. It now refuses before the build and names both commits. A descendant activates. A missing installed commit stops before the build. After adding the hand-install status, a configuration error initially made the stderr line appear twice. The fixed test observes one line across separate workers, an offline poll, and an early prerequisite-error exit, with no build, no check-in, and no execution of the changed CLI.
- `DOCKET_TEST_CLI=<compiled CLI> python3 -B scripts/updater_checks.py`: 49 passed. `python3 -B -m unittest discover -s scripts -p 'test_*.py'`: 91 passed. `python3 -B -m unittest discover -s scripts/mac -p 'test_*.py'`: 35 passed, one Swift SDK test skipped on Linux. `bash -n scripts/mac/check.sh` and `docket check` passed. The ticket check had unrelated existing warnings.
- Two original-head gates timed out at 3,300 seconds during machine process-limit pressure. They waited 2,421 and 2,138 seconds, respectively, for a slot. Both passed fmt and Clippy and reached the window tests. Neither recorded a failed assertion. The coordinator approved a longer final limit. One combined-head gate was cancelled before completion to fix the notice deduplication edge.

Final gate invocation:

```sh
cd ~/dev/utils/docket
timeout 7500 python3 ~/.agents/skills/dispatch/scripts/closeout.py gate docket-e7x.4 --gate-timeout 7200 --gate 'nice -n 19 env CARGO_BUILD_JOBS=3 RUST_TEST_THREADS=3 scripts/gate.sh'
```

The recorded command list has one entry: `nice -n 19 env CARGO_BUILD_JOBS=3 RUST_TEST_THREADS=3 scripts/gate.sh`. `gates.json` records exit 0 at the passing HEAD above. Terminal `t6g2` printed `check_gate docket-e7x.4: ok` and `gates fix/docket-e7x.4-updater-build: ok`. Earlier gate terminals were `t5xz`, `t60r`, `t60x`, and `t6g0`. No child pi sessions or previews were started.

## Review notes

- **Standards:** The merge keeps the consumer contract check on the scheduled build path. The new local outcome uses the existing worker transition table and adds no lint exception. No open findings.
- **Spec:** The scratch fixtures cover the required commands, both alias entry points, legacy enrollment advice, and the Mac install outcomes. The matched CLI does not bypass ancestry. No open findings.
- **Risk:** The ancestry check reads local Git history with replacement objects disabled. The updater rechecks ancestry at adoption and still verifies destination identities before moving files. The schedule writes the notice marker under the consent lock. Fixed one important finding: the prerequisite-error writer now preserves that marker. The integration tests exercise these paths with real Git and synthetic installs. Native launchd, signing, and a real unattended build were not verified here.

Protected files changed: `scripts/bootstrap`, `scripts/enrollment.py`, `scripts/mac/check.sh`, `scripts/mac/install.py`, `scripts/mac/test_check.py`, `scripts/managed.py`, `scripts/test_enrollment.py`, `scripts/updater.py`, `scripts/updater_checks.py`, and `scripts/updater_schedule.py`.

## Try it

For the Mac checks session: run `scripts/mac/check.sh` at the final HEAD in an isolated checkout. Expect `PASS: Updater enrollment and scheduled check-in (scratch home)`. The scratch LaunchAgent's program arguments must reach Cargo under exactly `/usr/bin:/bin:/usr/sbin:/sbin`. The scratch Mac install at a newer commit must refuse the ancestor before building, with both commits named, even after reviewing the installed CLI again. The same suite checks that a descendant activates, unreadable history stops, and a hand install reports one recovery line without running the changed CLI. As a native tool check, run `env PATH=/usr/bin:/bin:/usr/sbin:/sbin "$(command -v cargo)" --version` from the login shell and expect the Cargo version. Do not start or edit the owner's live LaunchAgent for this check.

After approval, the owner can revoke and enroll again from the updated checkout, using this machine's own name rather than the pinned desktop's. If the desktop still publishes an older revision, refusal is the expected result. No app preview, walkthrough, or video applies to these CLI and schedule changes.
